---
type: paper
title: "Escalate on Failure: A Single-Model Mode-Switching Cascade for Local Code Generation"
authors: [Brian K. Hudes]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.38055"
aliases: ["Hudes 2026 escalation"]
summary: "A preliminary report that switches one locally served coding model from fast tries to reasoning tries after failures, evaluated on the Aider Polyglot benchmark, which it describes."
review: draft
---

## What it shows

- Evaluates escalation schedules on the Aider Polyglot benchmark ([[gauthier2024polyglot]]), which it describes as the Aider Polyglot set of 225 Exercism exercises: 26 C++, 39 Go, 47 Java, 49 JavaScript, 34 Python and 30 Rust problems (Section 4 and Table 2).
- Describes the leaderboard's two-try rule as an initial try plus one retry with the test output, in contrast with its work-until-correct schedules (Section 1).
- Reports that, with matched settings, ten fast tries solved 205 of the 225 exercises and the escalation runs solved 215 to 222; the two-model cascade solved 219 in each of two runs (Abstract and Section 5).
- Finds that the gain is more exercises solved and not a lower median time to a passing solution, which is 10.3 s for the matched baseline and 10.9 to 14.8 s for the escalation runs (Abstract).

## Limits

The report is preliminary and its main results are work-until-correct solve counts, which it says are not comparable with two-try leaderboard scores (Section 8).
