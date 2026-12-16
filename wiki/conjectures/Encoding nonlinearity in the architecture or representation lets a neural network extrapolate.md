---
type: conjecture
summary: If the architecture and input representation encode the task's non-linearity so that every MLP module only needs to learn a nearly linear step, then the trained network extrapolates.
status: open
provenance: published
source: "[[xu2021how]]"
locator: "Hypothesis 1"
assumes: ["[[Squared loss]]", "[[Gradient descent (definition)]]"]
independent-of: [target, initialization, regime]
uses: ["[[Algorithmic alignment (definition)]]"]
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
review: draft
---

Let $\Phi$ be a target function on inputs $\mathcal{X}$ and let $\mathcal{M}$ be a neural network with $m$ MLP modules. Suppose there are $m$ linear functions $g_1, \dots, g_m$ such that replacing the MLP modules of $\mathcal{M}$ with the $g_i$ makes $\mathcal{M}$ compute $\Phi$. Then for every $\varepsilon > 0$ there is a training set $\{(x_i, \Phi(x_i))\}_{i=1}^n$ drawn from a distribution $\mathcal{P}$ on $\mathcal{X}$ such that $\mathcal{M}$ trained on it by gradient descent on the squared loss learns an $\hat\Phi$ with $\lVert \hat\Phi - \Phi \rVert < \varepsilon$.

> [!notation]
> - $\Phi$ — the target function the network is to learn.
> - $\mathcal{M}$ — the neural network, with its $m$ MLP modules.
> - $g_1, \dots, g_m$ — the linear functions that the modules are replaced by.
> - $\mathcal{P}$ — the distribution the training examples are drawn from, a subset of $\mathcal{X}$.
> - $\hat\Phi$ — the function the trained network computes.
> - $\varepsilon$ — the accuracy of the learned function.

```quote
(Linear algorithmic alignment). Let $f:\mathcal{X}\rightarrow\mathbb{R}$ be the underlying function and $\mathcal{N}$ a neural network with $m$ MLP modules. Suppose there exist $m$ linear functions $\{g_{i}\}_{i=1}^{m}$ so that by replacing $\mathcal{N}$’s MLP modules with $g_{i}$’s, $\mathcal{N}$ simulates $f$. Given $\epsilon>0$, there exists $\{(x_{i},f(x_{i}))\}_{i=1}^{n}\subset\mathcal{D}\subsetneq\mathcal{X}$ so that $\mathcal{N}$ trained on $\{(x_{i},f(x_{i}))\}_{i=1}^{n}$ by GD with squared loss learns $\hat{f}$ with $\|\hat{f}-f\|<\epsilon$.
```

## Remarks

- The hypothesis builds on the algorithmic alignment framework of [[xu2019whatchan]], which asks that the modules align with easy-to-learn functions; for extrapolation the modules must align with linear functions, because [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] says a ReLU module trained in the NTK regime becomes linear outside the training support.
- The source states the hypothesis for any $\Phi$, $\mathcal{M}$ and $\mathcal{P}$, and proves it only for the max degree task and the one-layer max-readout GNN ([[One-layer max-readout GNNs learn the max degree when the training features span R to the fourth]]); the norm $\lVert \hat\Phi - \Phi \rVert$ is not specified beyond the source's notation. The hypothesis itself fixes the objective and the algorithm — GD on the squared loss — and the training set it ranges over is any subset $\mathcal{D}\subsetneq\mathcal{X}$; it says nothing about the initialization or about any limit of widths or sample sizes.
- The encoding of the non-linearity may live in the architecture or in the input representation: the source's $n$-body experiments replace zero edge features with the pairwise force features and the same GNN then extrapolates to unseen masses and distances (Figure 6(b)).