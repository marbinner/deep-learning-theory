---
type: definition
kind: procedure
summary: An empirical risk minimizer that returns the same hypothesis on any sample whose inputs contain the inputs of the sample the algorithm was run on and whose labels agree with that hypothesis.
axis: algorithm
source: "[[steinke2020reasoning]]"
locator: "Section 1.2.2"
review: draft
---

A **consistent empirical risk minimization** is a deterministic empirical risk minimizer $A$ for the 0--1 loss with the property that, for every sample $S$, every hypothesis $f = A(S)$, and every sample $S'$ whose inputs contain every input of $S$, the algorithm returns $f$ whenever the labels of $S'$ agree with $f$ on every example of $S'$: $A(S') = f$. In particular this covers relabelling $S$ by $f$ and adding further examples labelled by $f$.

```quote
Intuitively, the consistency property we require says the following. Suppose the algorithm is run on some labelled dataset $(x,y)\in\mathcal{X}^{n}\times\{0,1\}^{n}$ to obtain an output hypothesis $h=A(x,y)$. If the dataset is relabelled to be perfectly consistent with $h$, then the algorithm should still output $h$ – i.e., $A(x,h(x))=h$. This should also hold if further examples are added to the dataset (where the additional examples are also consistent with $h$) – i.e., $A(x^{\prime},h(x^{\prime}))=h$ when $x\subset x^{\prime}$.
```

> [!notation]
> - $A$ — the empirical risk minimization algorithm: the rule that maps a sample to a hypothesis.

## Remarks

- The source writes the sample as a pair of an input matrix and a label vector, `(x,y)`, and the hypothesis as `h`; here the sample is $S$ and the hypothesis is the function the algorithm returns, in the wiki's notation.
- The property is not shared by every empirical risk minimizer: the source notes that when several minimizers exist, an algorithm can encode information about the sample in the choice among them, and that not every empirical risk minimizer has bounded conditional mutual information for that reason.
- [[Empirical risk minimization over a class of bounded VC dimension has bounded conditional mutual information]] is the result stated for such an algorithm.
