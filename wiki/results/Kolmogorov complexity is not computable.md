---
type: result
summary: No computer program takes an arbitrary finite binary string, outputs its Kolmogorov complexity and halts; the complexity is upper semi-computable but not computable.
rigor: proved
kind: proposition
provenance: published
source: "[[grunwald2004shannon]]"
locator: "Section 2.2.4, Problem and Lacuna"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
about: ["[[Kolmogorov complexity]]"]
review: draft
---

There is no computer program that, when given an arbitrary finite binary string $s$, outputs its [[Kolmogorov complexity (definition)|Kolmogorov complexity]] $C(s)$ and halts. The function $C$ is upper semi-computable but not computable.

```quote
Unfortunately $K(x)$ is not a recursive
function: the Kolmogorov complexity is
not computable in general. This means that
there exists no computer program that, when input an arbitrary string,
outputs the Kolmogorov complexity of that string and then halts.
While Kolmogorov complexity is upper semi-computable
(Section 1.2), it cannot be approximated in
general in a
practically useful sense; and even though
there
exist ‘feasible’, resource-bounded forms of Kolmogorov
complexity (Li and Vitányi 1997), these lack some of the elegant
properties of the original, uncomputable notion.
```

## Proof

The source states the fact in its Problem and Lacuna passage and does not prove it there. It notes that Kolmogorov complexity is upper semi-computable but cannot in general be approximated in a practically useful way, and that resource-bounded variants lack some properties of the uncomputable notion.

## Remarks

- The source writes the string `x` and the complexity `K(x)`; here they are $s$ and $C(s)$, following [[Kolmogorov complexity (definition)]].
- The fact is why a shortest program cannot in general be found by a program, and the source says this is why universal codes, considered in its Appendix A, are a practical middle ground between Kolmogorov complexity and Shannon information.
- The statement involves no part of a learning setup and holds independently of all seven parts.
