---
type: definition
kind: object
axis: target
summary: "Closed-book question answering on facts with a known correct answer, where a wrong answer may be corrected by rephrasing the question with no new evidence."
source: "[[gekhman2025inside]]"
locator: "Section 3.2"
review: draft
---

A **closed-book question with a scored answer pool** is a triple $(q, a^\star, \mathcal{A})$ of a question $q$ about a fact whose correct answer $a^\star$ is known, a pool $\mathcal{A}$ of candidate answers, and a way to label each candidate correct or incorrect by comparison with $a^\star$. The model answers $q$ without retrieval and without new evidence; a **rephrasing** of $q$ is a question with the same meaning and the same set of correct answers, and a wrong answer is **correctable by rephrasing** when some rephrasing of $q$ makes the model generate a correct answer. The pool in the results that hold under this definition is built by sampling: one greedy answer plus answers sampled at temperature 1, with the gold answer added by hand when sampling never produced it.

```quote
To approximate the set of plausible answers $\mathbf{\tilde{A}(o)}$, we (1) generate one answer with greedy decoding and (2) sample additional $1,000$ answers with a temperature of 1. [...] Next, (3) we add the gold answer from EntityQuestions (i.e., $\mathbf{o}$), when it was not sampled, which occurs in $64\%$ of questions on average.
```

> [!notation]
> - $q$ — the question, a prompt the model answers.
> - $a^\star$ — the correct answer to $q$, known to the evaluator.
> - $\mathcal{A}$ — the pool of candidate answers, each labeled correct or incorrect against $a^\star$.

## Remarks

- The definition is this page's own assembly of the setting [[gekhman2025inside]] studies — closed-book QA over (subject, relation, object) triplets with a unique answer, correctness judged against the gold answer — plus the rephrasing condition the open problem asks about, which no cited source measures. The quote is the source's description of how it builds the candidate pool (Section 3.2), the part of the setting the definition takes from it; the rephrasing condition is added here.
- The rephrasing condition is the part that makes the setting harder than the ones the cited results measure: a rephrased question changes the prompt, so it changes both the model's internal state and the answer it generates, and the setting has to say which of the two a measurement reads.
- The pool matters for what counts as a wrong answer: an answer outside the pool is not scored, and a model that refuses is not in the pool at all unless the setup says so.