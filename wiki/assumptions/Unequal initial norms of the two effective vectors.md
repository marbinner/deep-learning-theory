---
type: assumption
summary: The initial norms of the two effective vectors of the three-layer dynamics are unequal, together with a further inequality on their derivatives, which holds with probability one over the Gaussian initialization.
axis: initialization
source: "[[chen2024dynamics]]"
locator: "Assumption 1"
review: draft
---

The effective dynamics of the three-layer network is written in terms of two effective vectors, $\bm{a}$ and $\bm{c}$, assembled from the parameters of the network. The **blow-up initial-data condition** has two parts. First, their initial norms are unequal,

$$\lVert \bm{a}(0) \rVert \neq \lVert \bm{c}(0) \rVert ,$$

and second, a further inequality on their derivatives at time zero, which the source writes out for the two cases $\lVert \bm{a}(0) \rVert > \lVert \bm{c}(0) \rVert$ and $\lVert \bm{a}(0) \rVert < \lVert \bm{c}(0) \rVert$. The source calls this a sufficient condition for the blow-up property, notes that despite its peculiar form the event always occurs with probability one over the Gaussian initialization so the assumption is not restrictive, and gives an example whose initial norms are equal — $\lVert \bm{a}(0) \rVert = \lVert \bm{c}(0) \rVert = 1$ — and whose energy converges to $0$, so that without the condition the dynamics "may not blow up".

```quote
#### Assumption 1 (blow up initial data).

The initial norm of $\bm{a}$ and $\bm{c}$ is not equal. That is

$$\lVert\bm{a}(0)\rVert_{2}\neq\lVert\bm{c}(0)\rVert_{2}.$$ (12)

We also assume that

$$\left\{\begin{aligned} \|\dot{\bm{a}}(0)\|_{2}^{2}-\|\dot{\bm{c}}(0)\|_{2}^{2}-\|\bm{c}(0)\|_{2}^{2}(\|\bm{c}(0)\|_{2}^{2}-\|\bm{a}(0)\|_{2}^{2})\neq 0&,\|\bm{a}(0)\|_{2}>\|\bm{c}(0)\|_{2},\\
\|\dot{\bm{a}}(0)\|_{2}^{2}-\|\dot{\bm{c}}(0)\|_{2}^{2}-\|\bm{a}(0)\|_{2}^{2}(\|\bm{c}(0)\|_{2}^{2}-\|\bm{a}(0)\|_{2}^{2})\neq 0&,\|\bm{a}(0)\|_{2}<\|\bm{c}(0)\|_{2}.\\
\end{aligned}\right.$$
```

> [!notation]
> - $\bm{a}$ — the effective output vector of the three-layer dynamics, assembled from the output-layer parameters.
> - $\bm{c}$ — the effective innermost vector of the three-layer dynamics, assembled from the first-layer parameters.

## Remarks

- This is the condition under which the source proves the finite-time blow-up of the energy (its Theorem 1); the condensed solution of its Theorem 3 is stated under the separate final-stage condition (Assumption 2 of the source).
- The source's Remark 1 says the event "always occurs with probability $1$", so the assumption is not restrictive; its Example 1 shows an initial value problem whose energy converges to $0$, so the dynamics "may not blow up" without the condition.
- The source writes the two vectors as bold `\bm{a}` and `\bm{c}`; this wiki writes them the same way ([[Notation]]).