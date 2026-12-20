---
name: shift-left
description: >-
  The human notices that they have to repeatedly tell the clanker to make the same correction. By ordering the clanker to "shift left", the human is requesting
  that the clanker ensures that the mistake is not repeated by making a rule, an automatic check or other device which allows the clanker to not repeat the mistake
  or fix the mistake before the human is forced to order the fix.
---

# Shift left

The same correction was ordered more than once. Do not only make it again: make it unnecessary. After this, the
mistake is either impossible, or caught by something that runs before the human looks.

## 1. Name the mistake

1. Find every time the correction was ordered: this conversation, the newest parts of `documentation/DEVLOG/`, and
   the memory. If it is not plain which correction is meant, ask, and name the candidates.
2. Write the mistake as one sentence that can be checked with yes or no, such as "a posed question was renumbered"
   or "a line of code is longer than 120 characters". A mistake that cannot be checked cannot be shifted left.
3. Find why it came back. It is one of these:
   - nothing said not to do it;
   - something said so, but in a place that is not read at the moment the mistake is made;
   - it was read, but nothing checked it, so it slipped.

   The device has to mend that cause. A second note beside a note that was not read mends nothing.

## 2. Choose the device

Take the first of these that can catch the mistake. The further up, the less it depends on anyone remembering.

1. **Make it impossible.** Change the structure so that the mistake cannot be written: a type, one place for a
   value that stood in two, a script or tool that does the step in place of doing it by hand.
2. **A check that runs by itself.** A check in `.github/scripts/check-rules.sh`, a rule test in `tests/rules.rs`,
   or a hook or a denial in `.claude/settings.json`. Use this for anything a script can see in the files.
3. **A step in the procedure.** A line in the skill that is loaded when the work is done (`devlog`, `tests-doc`,
   `ub-mode` and the others), at the step where the mistake is made, or under "A change is done when" in
   `AGENTS.md`.
4. **A standing instruction.** A line in `CLAUDE.md` or `AGENTS.md`. Only for what holds in every task.
5. **A memory.** Only for what belongs to this human and not to the project.

Where the mistake is the human's wish and not yet a rule of the project, propose the rule's text for `RULES.md` in
the reply. `RULES.md` is changed only when the chief developer asks for that change, and `REQUIREMENTS.md` never.

One device for one mistake. If a weaker device for the same mistake already exists and failed, replace it or
move it: do not leave two that say the same.

## 3. Build it and prove it

1. Build the device, as small as it can be.
2. Make the mistake on purpose and see the device stop it, with a message that says what is wrong and how to mend
   it. Undo the mistake. A device that was not seen to catch the mistake is not done.
3. See that it does not fire on what is right: run it on the project as it stands.
4. Mend what the mistake left behind in the project now, so that the device starts from a clean state.
5. For a device of kind 3, 4 or 5 nothing can be run. Say so, and say what would have to be read, and when, for
   the mistake not to come back.

## 4. Record and report

1. A check or a test follows the project's own procedures: `tests-doc` for a test, `maintainer-guide` when a
   maintainer has to know of it, `terminology` for a new term.
2. Write the log's section with `devlog`: the mistake, how often it was corrected, its cause, the device, and how
   the device was shown to work. List the decision in `DECISIONS.md`.
3. Report in a few lines: the mistake, the cause, the device and where it lives, how it was proven, and what it
   does not catch.

## Not this

- Apologies ("Sorry", "I apologize", "I should have caught that", etc.)
- Affirmation or glazing ("You're absolutely right", "You are correct to push back", "Great catch", etc.)
- A promise to be more careful.
- A check so broad that it fails on right work, or so narrow that it catches only the last instance.
- A new rule for something that happened once. Ask whether it is worth a device when only one correction is found.
