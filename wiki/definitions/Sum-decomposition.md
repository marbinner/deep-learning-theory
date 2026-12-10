---
type: definition
kind: object
summary: A function on sets written as an output map applied to the sum of a per-element feature map.
source: "[[wagstaff2019limitations]]"
locator: "Definition 2.2"
review: draft
---

A **sum-decomposition** of a function $f$ on finite sets is a pair of maps $\psi$ and $\rho$ with

$$f(\mathcal{U}) = \rho\left(\sum_{s \in \mathcal{U}} \psi(s)\right)$$

for every finite set $\mathcal{U}$. The map $\psi$ is the **per-element feature map**, $\rho$ the **output map**, and the codomain of $\psi$ is the **latent space** $\mathcal{Z}$; its dimension $q$ is the **latent dimension**. The decomposition is **continuous** when $\psi$ and $\rho$ are continuous. A function is sum-decomposable, or continuously sum-decomposable, when it has a decomposition of that kind.

```quote
We say that a function $f$ is sum-decomposable if there are functions $\rho$ and $\phi$ such that

$$f(X)=\rho\bigl(\Sigma_{x\in X}\phi(x)\bigr).$$

In this case, we say that $(\rho,\phi)$ is a sum-decomposition of $f$. [...] Given a latent space $Z$, we say that $f$ is sum-decomposable via $Z$ when this expression holds for some $\phi$ whose codomain is $Z$, i.e. $\phi:\mathfrak{X}\to Z$. [...] We say that $f$ is continuously sum-decomposable when this expression holds for some continuous functions $\rho$ and $\phi$.
```

> [!notation]
> - $\mathcal{U}$ — a finite set, the input of a function on sets.
> - $s$ — an element of such a set.
> - $\psi$ — the per-element feature map of a sum-decomposition.
> - $\rho$ — the output map of a sum-decomposition.
> - $\mathcal{Z}$ — the latent space: the space in which the per-element features are summed.
> - $q$ — the latent dimension: the dimension of the latent space.

## Remarks

- The sum does not depend on the order of the elements, so every sum-decomposition is permutation invariant. The converse holds exactly for a countable universe ([[A permutation-invariant function on a countable universe is a sum-decomposition]]), and with continuous maps it needs a latent dimension at least the set size ([[A sum-decomposition with a latent dimension below the set size is not universal]]).
- The source writes `\phi` for the per-element map; this wiki writes $\psi$, because $\varphi$ is the activation. The source's `Z` is the latent space and its `N` its dimension; this wiki writes $\mathcal{Z}$ and $q$, because the letter N counts the elements of a set on this page and the letter k is an index.
- A sum-decomposition is a form that a function may have, not a network. A network that computes one is a [[Sum-decomposition architecture]].
