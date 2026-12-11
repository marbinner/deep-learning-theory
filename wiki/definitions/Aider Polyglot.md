---
type: definition
kind: object
family: benchmark
summary: "A benchmark of 225 Exercism coding exercises in C++, Go, Java, JavaScript, Python and Rust, scored by the share solved within two tries."
source: "[[hudes2026escalate]]"
locator: "Section 1, Section 4 and Table 2"
measures: "The code-editing ability of a model: the share of 225 Exercism coding exercises that it solves through aider."
domain: code
metric: "The share of the 225 exercises that the model solves within two tries, the leaderboard-style score: an initial try plus one retry with the test output."
items: 225
review: draft
---

**Aider Polyglot** is a benchmark of 225 Exercism coding exercises in C++, Go, Java, JavaScript, Python and Rust, which a model solves by editing code through aider. The 225 are the exercises that at most three of seven coding models solved out of the 697 that Exercism provides in those languages, with 26 C++, 39 Go, 47 Java, 49 JavaScript, 34 Python and 30 Rust problems (the [aider blog](https://aider.chat/2024/12/21/polyglot.html) introduces the benchmark; [[hudes2026escalate]], Section 4 and Table 2, gives the counts). The leaderboard scores a model by the share of the 225 exercises that it solves within two tries, an initial try plus one retry with the test output ([[hudes2026escalate]], Section 1).

```quote
The benchmark is the Aider Polyglot set of 225 Exercism exercises.
```
