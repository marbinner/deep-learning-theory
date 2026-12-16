---
type: assumption
summary: The target of the task is the language of one program of the representation scheme, whose descriptional complexity is bounded by a constant the learner receives, and the learner outputs a representation of that size defining the language.
axis: target
source: "[[yang2026bounds]]"
locator: "Section 2.5, the procedure before the definition of length complexity"
review: draft
---

The target function of the task is the language defined by one program of a representation scheme — in the source's setting, a C-RASP program, whose languages are the same as those of $(1,\log n)$-precision transformers — and the descriptional complexity of that program is bounded by a constant the learner receives. The learner must output a representation whose size is at most that bound, whose language agrees with the training strings on all strings up to the bound, and whose language is the target language.

> [!notation]
> - $c$ — the known upper bound on the descriptional complexity, in the representation scheme, of the program that defines the target language; the source receives it as the maximum descriptional complexity in step 1 of its procedure.

```quote
Suppose we want to learn a hypothesis $L$, and we know that $L$ has descriptional complexity (with respect to ${\mathcal{L}}$) at most $n$. Up to what string length do we need to see training strings, so that we can learn a representation $E$ with ${\mathcal{L}}(E)=L$ of size at most $n$?
```

## Remarks

- The passage the note quotes uses $n$ for the size bound and for the size of the representation the learner outputs, while Definition 2.5 and the formula for $f_{\mathcal{L}}(c)$ use $c$ for the bound on the descriptional complexity. The source keeps the two apart in its own procedure: step 1 receives the maximum descriptional complexity $c$, and step 4 outputs a representation whose size is at most $n$, whose language agrees with the training set on strings of length at most $n$, and which defines the target language.
- The source states the learning problem this way in the paragraph before [[Length complexity]] and answers it with the computability of the length complexity: the strings of length up to the length complexity of the size bound suffice to distinguish any two hypotheses of that size, so a computable bound on it gives a terminating learning procedure.
- The learner's task is the conjunction of the two conditions in step 4 of that procedure: the language of the output representation agrees with the training set on every string of length at most the bound, and it equals the target language. The source says that assuming the true hypothesis has descriptional complexity at most $c$, length generalization ensures the uniqueness of the language of the output, so the second condition is what the first pins down.
- The condition fixes the target only: it says nothing about the data, the architecture or the training algorithm, so a result that assumes it is independent of those parts.
- The bound is known to the learner in the source's procedure; without it the question is not well posed, since the length needed grows with the size of the target program.