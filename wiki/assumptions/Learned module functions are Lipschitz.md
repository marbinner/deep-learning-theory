---
type: assumption
summary: "The functions that training returns for the modules are Lipschitz: one bounded change of the input produces one bounded change of the output, with one constant L1 for all of them."
axis: algorithm
source: "[[xu2019whatchan]]"
locator: "Theorem 3.6, assumption c)"
review: draft
---

The learned functions $\hat{\psi}_j$ of the modules are Lipschitz with one constant: for every module $j$ and every pair of inputs $x$, $\hat{x}$,

$$\lVert \hat{\psi}_j(x) - \hat{\psi}_j(\hat{x}) \rVert \le L_1 \lVert x - \hat{x} \rVert,$$

for some constant $L_1$.

```quote
c) Lipschitzness. The learned functions $\hat{f}_{j}$ satisfy $\|\hat{f}_{j}(x)-\hat{f}_{j}(\hat{x})\|\leq L_{1}\|x-\hat{x}\|$, for some $L_{1}$. [...] In our analysis, the Lipschitz constants and the universe size are constants going into $O(\epsilon)$ and $O(\delta)$.
```

> [!notation]
> - $\hat{\psi}_j$ — the function that training returns for module $j$: the learned replacement of the correct step $\psi_j$, as in [[Algorithmic alignment (definition)]].
> - $L_1$ — the Lipschitz constant of the learned module functions.

## Remarks

- The source states the condition as one of the three assumptions "Under the following assumptions" that its Theorem 3.6 is proved under, beside the two conditions on the learning algorithm, and this note follows it on the `algorithm` axis: the condition restricts the functions the algorithm returns, not what a run does on its own.
- It is a condition on what training returns and not on the architecture, in the sense of [[Lipschitz learned model]]: the Lipschitz constant of a trained network depends on its weights, and the architecture alone does not bound it. This note states the version the source uses, one constant shared by the learned functions of all the modules, and the source's constant $L_1$ goes into the $O(\varepsilon)$ and $O(\delta)$ of the conclusion of its Theorem 3.6 (Section 3.2).
- The proof of [[Better algorithmic alignment improves the sample complexity]] uses it to bound the error that a learned module injects into the inputs of the next module, so that the perturbations of [[Algorithm stability under perturbed inputs]] stay bounded as they pass through the network.
