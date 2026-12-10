---
type: definition
kind: property
summary: A classifier is compressible when another classifier with few discrete parameters agrees with its scores on every training example to within a tolerance.
source: "[[arora2018stronger]]"
locator: "Definition 1"
review: draft
---

Let $f$ be a classifier that assigns a real score to each of $k$ classes, let $S$ be the training sample, and let $\mathcal{G} = \{g_z : z \in \mathcal{Z}\}$ be a class of classifiers whose members are indexed by a parameter set $z$. The classifier $f$ is **$(\gamma, S)$-compressible** via $\mathcal{G}$ when there is a parameter set $z$ such that for every $x \in S$ and every class $y$,

$$|f(x)[y] - g_z(x)[y]| \le \gamma .$$

The definition says that the scores of $f$ on the training sample can be reproduced by a member of a simpler class, to within $\gamma$, and it says nothing about inputs outside $S$. The class is simple in that $z$ is a set of $q$ parameters, each of which takes at most $r$ discrete values.

```quote
Definition 1 (($\gamma$,$S$)-compressible) . Let $f$ be a classifier and $G_{\mathcal{A}}=\{g_{A}|A\in\mathcal{A}\}$ be a class of classifiers. We say $f$ is ($\gamma,S$)-compressible via $G_{\mathcal{A}}$ if there exists $A\in\mathcal{A}$ such that for any $x\in S$, we have for all $y$
```

> [!notation]
> - $g_z$ — the compressed classifier: the member of $\mathcal{G}$ given by the parameter set $z$.
> - $\mathcal{G}$ — the class of compressed classifiers: the classifiers $g_z$ indexed by the parameter sets $z \in \mathcal{Z}$.
> - $\mathcal{Z}$ — the set of parameter sets from which the compressed classifier is drawn.
> - $z$ — the parameter set of the compressed classifier.
> - $q$ — the number of parameters in $z$.
> - $r$ — the number of discrete values each parameter of $z$ takes.
> - $\gamma$ — the agreement tolerance: the largest difference allowed between the score of $f$ and that of $g_z$ on a training input.
> - $s$ — the helper string: a string fixed before the training sample is seen, which the compressed classifier may use.

## Remarks

- The source writes the parameter set `A` and the class `G_{\mathcal{A}}`; here the parameter set is $z$ and the class is $\mathcal{G}$, following this wiki's notation for an index and for a set.
- The source's compression of a deep network uses a helper string $s$ of random matrices with entries $\pm 1$, fixed before the training sample (Algorithm 1). It also suggests, as an improvement, incorporating the random initial weights into the helper string, so that only the change from the initialization has to be encoded (Section 4).
- Compressibility is a property of the pair $(f, S)$, not of a hypothesis class: the source stresses that it fixes no class that contains $f$ and needs only that some member of $\mathcal{G}$ agrees with $f$ on the sample.
