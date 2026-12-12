## ADDED Requirements

### Requirement: sj task done takes several tasks at once
`sj task done <change> <task>...` SHALL accept several task numbers, ranges written
`<first>-<last>` (every task from `<first>` to `<last>` in file order), and `all` (every open
task). It SHALL check each task as it checks one, in file order, printing its line per task.
A task the gate refuses SHALL leave its box unchecked without stopping the others, and the
command SHALL then exit 1. When a number or range end names no task, a range has no start or end, or a range's first
task comes after its last in the file, it SHALL exit 2 before checking any box. `all` with no
open task SHALL print `task: none open` and exit 0.

#### Scenario: LOOP-068 A range checks every task in it
- **WHEN** mode is `guided`, change `c` has open tasks 1.1, 1.2, 1.3 and 2.1, and `sj task done c 1.1-1.3` runs
- **THEN** tasks 1.1, 1.2 and 1.3 are checked, 2.1 is not, a `task: done` line is printed for each of the three, and it exits 0

#### Scenario: LOOP-069 Several numbers and all
- **WHEN** mode is `guided`, change `c` has open tasks 1.1, 1.2, 1.3 and 2.1, `sj task done c 1.1 2.1` runs, and then `sj task done c all` runs
- **THEN** the first call checks only 1.1 and 2.1, the second checks 1.2 and 1.3, and `tasks.md` differs from the original only in those four boxes

#### Scenario: LOOP-070 A refused task in a batch leaves the others checked
- **WHEN** mode is `strict`, tasks 1.1 and 1.3 name proven scenarios, task 1.2 names a scenario with no red run, and `sj task done c 1.1-1.3` runs
- **THEN** 1.1 and 1.3 are checked, 1.2 is not, the output has `task: refused` and `unproven <ID> (no red run recorded)` for 1.2, and it exits 1; once every task is checked, `sj task done c all` prints `task: none open` and exits 0

#### Scenario: LOOP-071 An unknown task number checks nothing
- **WHEN** change `c` has tasks 1.1 to 1.3 and `sj task done c 1.1-1.9` runs
- **THEN** it exits 2 with an error containing `no task 1.9`, and `tasks.md` is unchanged

#### Scenario: LOOP-072 A reversed range checks nothing
- **WHEN** change `c` has open tasks 1.1 to 1.3 and `sj task done c 1.3-1.1` runs
- **THEN** it exits 2 with an error containing `range 1.3-1.1 runs backwards`, and `tasks.md` is unchanged; likewise `sj task done c 1.1-` exits 2 with `range 1.1- has no end` and `sj task done c -1.3` with `range -1.3 has no start`
