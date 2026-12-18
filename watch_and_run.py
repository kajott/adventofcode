#!/usr/bin/env python3
"""
Check for changes in a program file, re-run it, time and verify it.
"""
import argparse
import os
import re
import subprocess
import sys
import time

StepDescriptions = {
    # default rule is ("run", "FILE")
    ".exe": [ ("run",     "wine FILE") ],
    ".py":  [ ("run",     "python -u FILE") ],
    ".rs":  [ ("compile", "rustc -O FILE"), (None, "BASE") ],
    ".c":   [ ("compile", "gcc -O3 FILE"),  (None, "a.out") ],
    ".cpp": [ ("compile", "g++ -O3 FILE"),  (None, "a.out") ],
}

BreakMenu = [
    ("C",   "[c]continue",   ":nop"),
    ("QEX", "[q]uit",        ":quit"),
    ("RN",  "[r]eset",       ":reset"),
    ("P",   "[p]ipe",        ":pipe"),
    ("G",   "[g]olfchecker", "python PROGDIR/golfchecker.py FILE"),
]

def get_break_cmd(letter: str):
    letter = letter.upper()[:1]

class Runner:
    def __init__(self, initial_file: str, initial_step: str = "init"):
        self.step = initial_step
        self.code = 0
        self.mtime = 0
        self.size = 0
        self.runtime = 0
        self.output = []
        self.steps = []
        self._set_current_file(initial_file)

    def _set_current_file(self, filename: str):
        self.current_file = filename
        self.current_base, ext = os.path.splitext(filename)
        self.steps.extend(StepDescriptions.get(ext, [("run", "./FILE")]))

    def _resolve_command(self, command: str) -> list[str]:
        return [arg
            .replace('FILE', self.current_file)
            .replace('BASE', self.current_base)
            .replace('PROGDIR', os.path.dirname(sys.argv[0]))
        for arg in command.split()]

    def process(self, run_args: list[str], expect_results: list[set[str]] = [], redirect: str|None = None):
        # get file information
        try:
            self.step = "stat"
            s = os.stat(self.current_file)
            self.mtime = s.st_mtime
            self.size = s.st_size
        except OSError as e:
            self.code = e.errno
            return self

        # execute steps
        while self.steps:
            step, command = self.steps.pop(0)
            command = self._resolve_command(command)
            if not step:  # handle special "None" step that just changes the file to be handled
                self._set_current_file(command[0])
                continue
            self.step = step
            is_run_step = step.lower().startswith("run")
            if is_run_step: command.extend(run_args)
            self.run(command, is_run_step * len(expect_results), redirect=(is_run_step and redirect))
            if not is_run_step:
                self.runtime = 0  # record time for final run step only
            if self.code:
                break  # command failed

        # verify results
        if (self.step == "run") and not(redirect) and not(self.code) and expect_results:
            self.step = "verify"
            self.code = sum(not(res in exp) for res, exp in zip(self.output + ["?!"] * len(expect_results), expect_results))
        return self

    def run(self, command: str|list[str], capture_lines: int = 0, status: bool = False, redirect: str|None = None):
        self.output = []
        if isinstance(command, str):
            command = self._resolve_command(command)
        time_str = time.strftime("%Y-%m-%d %H:%M:%S")
        command_str = " ".join((f'"{arg}"' if (' ' in arg) else arg) for arg in command)
        print(f"\x1b[1;2m[{time_str}] {self.step}: \x1b[0;2m{command_str}\x1b[0m")
        t0 = time.time()
        try:
            if redirect:
                proc = subprocess.Popen(command, stdout=open(redirect, 'wb'))
            elif capture_lines:
                proc = subprocess.Popen(command, stdout=subprocess.PIPE)
                try:
                    for line in proc.stdout:
                        line = line.decode(errors='replace')
                        sys.stdout.write(line)
                        sys.stdout.flush()
                        line = line.strip()
                        if line:
                            self.output.append(line)
                            if len(self.output) > capture_lines:
                                del self.output[0]
                except KeyboardInterrupt:
                    self.step += " abort"
                    proc.send_signal(2)
            else:
                proc = subprocess.Popen(command)
            try:
                self.code = proc.wait()
            except KeyboardInterrupt:
                self.step += " abort"
                self.code = -2
        except OSError as e:
            self.step += " exec"
            self.code = e.errno
        self.runtime = time.time() - t0
        if redirect:
            print("output redirected to", redirect)
        if status:
            if self.code: print(f"\x1b[1;31mFAILED\x1b[22m (code {self.code})\x1b[0m")
            else:         print(f"\x1b[1;2mdone\x1b[22m in {self.runtime*1000:.1f} ms\x1b[0m")
        return self

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("program", help="program to run")
    parser.add_argument("args", nargs='*', help="run (not compile!) arguments")
    parser.add_argument("-w", "--wait", metavar="MS", type=int, default=250,
                        help="poll interval in milliseconds (default: %(default)s)")
    args = parser.parse_args()

    if not os.path.exists(args.program):
        print(f"FATAL: program file '{args.program}' doesn't exist")
        sys.exit(1)

    # parse possible results from TASK.md, if available
    results = []
    try:
        part = 0
        with open("TASK.md", errors='replace') as f:
            for line in f:
                # part header?
                if m := re.match(r'\#+ \s* part \s* (\d) \s*$', line, flags=re.I+re.X):
                    part = int(m.group(1))
                    while len(results) < part: results.append(set())
                if part:
                    # puzzle result?
                    if m:= re.match(r'your puzzle answer was `([^`]+)`', line, flags=re.I):
                        results[part - 1].add(m.group(1))
                    # possible example results?
                    results[part - 1] |= set(re.findall(r'_`([^`]+)`_', line))
        # prune empty results
        while results and not(results[-1]):
            results.pop()
        # restrict to single part, depending on filename
        if m := re.search(r'_part(\d)', os.path.basename(args.program), flags=re.I):
            part = int(m.group(1)) - 1
            results = [results[part]] if (part < len(results)) else []
    except EnvironmentError:
        pass  # no TASK.md, no problem
    if results:
        print(f"Expecting {len(results)} result{'s' if len(results) > 1 else ''}.")

    working = None
    dt = args.wait * 0.001
    do_run = True
    pipe = False

    while True:
        if do_run:
            # run and evaluate it
            pipe = os.path.splitext(args.program)[0] + ".output.log" if pipe else None
            current = Runner(args.program).process(args.args, results, redirect=pipe)
            pipe = False

            if current.code:
                background = 45 if (current.step == "verify") else 41
            elif working and (current.size < working.size):
                background = 42
            else:
                background = 44

            time_str = f"{current.runtime*1000:.1f} ms" if current.runtime else ""
            size_str = f"{current.size:5d} bytes"
            dsize = current.size - (working.size if working else current.size)
            if not working: dsize_str = ""
            elif dsize > 0: dsize_str = f"(+{dsize})"
            elif dsize < 0: dsize_str = f"({dsize})"
            else:           dsize_str = "(+/-0)"
            status_str = (f"{current.step.upper()} ERROR\x1b[22m (code {current.code})") if current.code else "OK"

            print(f"\x1b[{background};97;38;5;255m{time_str:>13s} | {size_str:>11s} {dsize_str:>7s} | \x1b[1m{status_str}\x1b[K\x1b[0m")
            if not(current.code) and (not(working) or (current.size < working.size)):
                working = current
        else:
            do_run = True

        # wait for changes
        try:
            while True:
                time.sleep(dt)
                try:
                    mtime, size = os.path.getmtime(args.program), os.path.getsize(args.program)
                except EnvironmentError:
                    mtime = size = 0
                if (mtime > (current.mtime + 0.5 * dt)) or (size != current.size):
                    break
            # artificial extra delay to give the editor time to actually write the file
            time.sleep(0.01)
        except KeyboardInterrupt:
            # show the break menu
            prompt = "\r\x1b[KBREAK: " + " ".join(key for _,key,*_ in BreakMenu) + " => "
            cmd = None
            while not cmd:
                try:
                    i = input(prompt).upper()[:1]
                except (EOFError, KeyboardInterrupt):
                    print()
                    i = ""
                def get_break_cmd(i):
                    for keys, name, cmd in BreakMenu:
                        if i in keys: return name, cmd
                    return None, None
                name, cmd = get_break_cmd(i or "Q")
            if   cmd == ":nop":   pass
            elif cmd == ":quit":  break
            elif cmd == ":pipe":  pipe = True
            elif cmd == ':reset': working = None
            else:
                Runner(args.program, name.replace('[', '').replace(']', '').lower()).run(cmd, status=True)
                do_run = False
