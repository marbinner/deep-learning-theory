---
type: assumption
summary: The class of compressed classifiers, and its helper string, are fixed before the training sample is drawn, so only the parameter set inside the class is chosen from the sample.
axis: algorithm
source: "[[arora2018stronger]]"
locator: "Section 2 and Theorem 2.1"
review: draft
---

The class of compressed classifiers $\mathcal{G}$ is fixed before the training sample is drawn. In [[arora2018stronger]] this is expressed by a helper string $s$, which is arbitrary but fixed before the training samples are seen: the class is built with $s$, but $s$ is fixed and only the parameter set $z$ is chosen with the help of the sample. A class chosen after seeing the sample, such as the singleton $\{f\}$ of the trained classifier, is not covered.

```quote
We also consider a different setting where the compression algorithm is allowed a“helper string” $s$, which is arbitrary but fixed before looking at the training samples. [...] Suppose $G_{\mathcal{A},s}=\{g_{A,s}|A\in\mathcal{A}\}$ where $A$ is a set of $q$ parameters each of which can have at most $r$ discrete values and $s$ is a helper string.
```

> [!notation]
> - $g_z$ — the compressed classifier: the member of $\mathcal{G}$ given by the parameter set $z$.
> - $\mathcal{G}$ — the class of compressed classifiers: the classifiers $g_z$ indexed by the parameter sets $z \in \mathcal{Z}$.
> - $\mathcal{Z}$ — the set of parameter sets from which the compressed classifier is drawn.
> - $z$ — the parameter set of the compressed classifier.
> - $q$ — the number of parameters in $z$.
> - $r$ — the number of discrete values each parameter of $z$ takes.
> - $s$ — the helper string: a string fixed before the training sample is seen, which the compressed classifier may use.

## Remarks

- The condition is what makes the counting argument valid: the union bound is over the $r^q$ parameter sets $z$ only, with the class and its helper string fixed. If the class could depend on the sample, one could take $\mathcal{G}=\{f\}$ for the trained classifier $f$, and the theorem would claim a bound on the test error of $f$ with no complexity term.
- Allowing a helper string only enlarges the family of classes that may be used, and the theorem holds for each fixed string. [[A compressible classifier generalizes]] states the theorem without a helper string, which is the case in which the class itself is fixed in advance.
