---
type: definition
kind: procedure
summary: The rule that returns the shortest program which fits every training example exactly, with description length measured in bits.
axis: [algorithm, objective]
source: "[[manoj2023interpolation]]"
locator: "Section 1 (Introduction); the formal setup in Section 2"
review: draft
---

The **interpolating minimum description length rule** takes a training set $S$ and returns the predictor $h$ with the smallest description length $\lvert h \rvert$ among all predictors that fit every example of $S$, that is, whose training error is zero. A predictor is a program in a fixed prefix-free Turing-complete language, and its description length $\lvert h \rvert$ is the length of that program in bits, so the rule is a learning rule from training sets to programs. It fixes the algorithm — the search over programs, and the choice among them — and it fixes the objective, because it requires the training error to be zero rather than balancing it against the description length.

```quote
We consider the minimum description length learning rule $\mathsf{MDL}(S)$, which returns the predictor with minimal description length (in some universal description or programming language) that fits the training set. [...] A learning rule is a mapping $A:S\mapsto\mathsf{h}$ from training sets to predictors. To formalize the notion of description length with a universal description language, we can think of the predictors $\mathsf{h}$ as programs in some prefix-unambiguous Turing complete programming language, and we use $\left\lvert\mathsf{h}\right\rvert$ to denote program or description length in bits.
```

> [!notation]
> - $h$ — a predictor, which is a program in the fixed description language, with description length $\lvert h \rvert$ in bits.
> - $\hat e(h)$ — the training error of $h$: the fraction of the training examples that it does not fit.
> - $e(h)$ — the error of $h$ on a new example drawn from the source distribution.

## Remarks

- The rule is called `MDL` in the source. It is not the two-part code of the older minimum description length literature, and it is not the penalized maximum likelihood estimator of the statistical version: it fixes the training error at zero and pays for that in the length of the program.
- The source notes that the rule is uncomputable. It is a reference rule, and the results about it hold for any interpolating rule whose description length is bounded in the same way.
- The source considers a second, more limited notion of description: the minimal runtime of a program that fits the data, or the minimal number of edges of a network. Its results do not apply to those, because the short program it constructs has double-exponential runtime.
