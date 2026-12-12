---
type: definition
kind: procedure
axis: algorithm
summary: A learning scheme that compresses a labelled sample to a few of its examples and a short side message, from which the labels of the whole sample can be reconstructed.
source: "[[moran2015sample]]"
locator: "Section 1.2"
review: draft
---

Let $\mathcal{F} \subseteq \{0,1\}^{\mathcal{X}}$ be a concept class and let $\mathcal{J}$ be a finite set. A **sample compression scheme** for $\mathcal{F}$ with kernel size $k$ and side information $\mathcal{J}$ is a pair of maps $(\kappa, \varrho)$ with the following two properties. The compression map $\kappa$ takes a labelled sample $(Y, y)$, where $Y$ is a finite multiset of inputs and $y = f^\star|_Y$ for some concept $f^\star \in \mathcal{F}$, to a pair $((U, y_U), \iota)$ with $U \subseteq Y$, $|U| \le k$, $y_U = y|_U$ and $\iota \in \mathcal{J}$. The reconstruction map $\varrho$ takes such a pair to a hypothesis $f : \mathcal{X} \to \{0,1\}$ that agrees with $y$ on every example of $Y$, so that $\varrho(\kappa(Y,y))|_Y = y$. The **size** of the scheme is $k + \log_2 |\mathcal{J}|$.

```quote
A sample compression scheme takes a long list of samples and compresses it to a short sub-list of samples in a way that allows to invert the compression. Formally, a sample compression scheme for $C$ with kernel size $k$ and side information $I$, where $I$ is a finite set, consists of two maps $\kappa,\rho$ for which the following hold: [...] is so that for all $(Y,y)$ in $L_{C}(\infty)$, $$\rho(\kappa(Y,y))|_{Y}=y.$$
```

> [!notation]
> - $\kappa$ — the compression map: it sends a labelled sample to a subsample and an element of the side information.
> - $\varrho$ — the reconstruction map: it sends a subsample and an element of the side information to a hypothesis.
> - $\mathcal{J}$ — the side information: a finite set from which the compression sends one element.
> - $Y$ — the multiset of inputs in a labelled sample.
> - $U$ — the multiset of inputs that the compression keeps, a sub-multiset of $Y$.
> - $\iota$ — the element of the side information that the compression sends.

## Remarks

- The source writes the concept class as `C`, the side information as `I`, the reconstruction map as `\rho`, the labels of the kept subsample as `z` and the element of the side information as `i`. Here the class is $\mathcal{F}$, the side information is $\mathcal{J}$ because $I$ is the identity matrix, the reconstruction map is $\varrho$, the labels are $y_U$, and the element is $\iota$ because $i$ is an index of a training example.
- The source counts logarithms in base $2$ and calls $k + \log |\mathcal{J}|$ the size of the scheme; here $k$ is the kernel size, a count, and the text says what it counts.
- A compression scheme is a learner: given a sample, it compresses the sample and returns the reconstruction. The definition asks that the reconstruction reproduce the labels of the whole sample, so the learner fits its training sample exactly.
