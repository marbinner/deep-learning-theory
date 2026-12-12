---
type: result
summary: Stochastic quantization of a gradient into s levels is unbiased with variance at most min(p/s², sqrt(p)/s) times the squared norm, and SGD on a smooth objective keeps the full-precision rate up to that variance.
rigor: proved
kind: theorem
provenance: published
source: "[[alistarh2017qsgd]]"
locator: "Lemma 3.1, Theorems 3.4 and 3.5"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Lipschitz gradient of the training objective]]", "[[The stochastic gradient has bounded second moment]]", "[[Parameters in a bounded convex set]]"]
independent-of: [data, target, architecture, initialization, regime]
shows: []
quantity: []
review: draft
---

Let $g$ be a stochastic gradient of the training objective $\mathcal{L}$ at the parameters $\theta$, with second moment bounded by $G$ ([[The stochastic gradient has bounded second moment]]), and let $Q_s$ be its stochastic quantization into $s$ levels: every coordinate is replaced by one of $s$ equally spaced levels of the gradient norm, chosen at random so that the coordinate keeps its value in expectation. Then the quantized gradient $\widetilde g = Q_s(g)$ is unbiased,

$$\mathbb{E}[\widetilde g] = g ,$$

and its noise has a variance bounded by a factor of the squared gradient norm,

$$\mathbb{E}\bigl[ \lVert \widetilde g - g \rVert^2 \bigr] \le \min\Bigl( \frac{p}{s^2}, \frac{\sqrt{p}}{s} \Bigr) \lVert g \rVert^2 ,$$

where $p$ is the number of parameters. The second factor of the minimum, $\sqrt{p}/s$, is the one that is small when the number of levels grows: with $s = \sqrt{p}$ levels the variance is at most twice the squared gradient norm, and the quantized gradient costs $2.8p + 32$ bits to communicate instead of $32p$.

The convergence follows by feeding the quantization variance into the standard SGD guarantees the source cites (Section 3.2). On a smooth convex objective with parameters in a bounded convex set ([[Parameters in a bounded convex set]]) and step size $1/(U + \sqrt{N_{\mathrm{w}}}/\gamma)$, $N_{\mathrm{w}}$ the number of workers, $\gamma$ a constant of the smoothness, $U$ the smoothness constant ([[Lipschitz gradient of the training objective]]), parallel quantized SGD reaches excess risk at most $\varepsilon$ in

$$T = O\Bigl( D^2 \cdot \max\Bigl( \frac{2G'}{N_{\mathrm{w}}\,\varepsilon^2}, \frac{U}{\varepsilon} \Bigr) \Bigr) \quad \text{iterations},$$

the same rate as parallel full-precision SGD (Corollary 2.2 of the source, which rephrases its Theorem 2.1, itself quoted from Bubeck's Theorem 6.3) with the bound $G'$ in place of the bound $G$ on the second moment (Theorem 3.4). On a smooth possibly non-convex objective, with constant step size $O(1/U)$ and a random stopping time supported on the first $N$ steps, the mean square gradient norm at that stopping time obeys

$$\frac{1}{U} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta) \rVert^2 \bigr] \le O\Bigl( \frac{\sqrt{U\,(\mathcal{L}(\theta_1) - \mathcal{L}^\star)}}{N} + \frac{\min(p/s^2, \sqrt{p}/s)\, G}{U} \Bigr)$$

(Theorem 3.5).

```quote
Lemma 3.1. For any vector $\bm{v}\in\R^{n}$, we have that (i) $\E[Q_{s}(\bm{v})]=\bm{v}$ (unbiasedness), (ii) $\E[\|Q_{s}(\bm{v})-\bm{v}\|_{2}^{2}]\leq\min(n/{s^{2}},\sqrt{n}/s)\|\bm{v}\|_{2}^{2}$ (variance bound), and (iii) $\E[\|Q_{s}(\bm{v})\|_{0}]\leq s(s+\sqrt{n})$ (sparsity). [...] Let $\mathcal{X},f,L,\bm{x}_{0}$, and $R$ be as in Theorem 2.1. Fix $\epsilon>0$. Suppose we run parallel QSGD with $s$ quantization levels on $K$ processors accessing independent stochastic gradients with second moment bound $B$, with step size $\eta_{t}=1/(L+\sqrt{K}/\gamma)$, where $\gamma$ is as in Theorem 2.1 with $\sigma=B^{\prime}$, where $B^{\prime}=\min\left(\frac{n}{s^{2}},\frac{\sqrt{n}}{s}\right)B$. Then if $T=O\left(R^{2}\cdot\max\left(\frac{2B^{\prime}}{K\epsilon^{2}},\frac{L}{\epsilon}\right)\right),\textnormal{ then }\E\left[f\left(\frac{1}{T}\sum_{t=0}^{T}\bm{x}_{t}\right)\right]-\min_{\bm{x}\in\mathcal{X}}f(\bm{x})\leq\epsilon.$ [...] Let $f:\R^{n}\to\R$ be a $L$-smooth (possibly nonconvex) function, and let $\bm{x}_{1}$ be an arbitrary initial point. Let $T>0$ be fixed, and $s>0$. Then there is a random stopping time $R$ supported on $\{1,\ldots,N\}$ so that QSGD with quantization level $s$, constant stepsizes $\eta=O(1/L)$ and access to stochastic gradients of $f$ with second moment bound $B$ satisfies $\frac{1}{L}\E\left[\|\nabla f(\bm{x})\|_{2}^{2}\right]\leq O\left(\frac{\sqrt{L(f(\bm{x}_{1})-f^{*})}}{N}+\frac{\min(n/s^{2},\sqrt{n}/s)B}{L}\right).$
```

> [!notation]
> - $s$ — the number of quantization levels of the stochastic quantization: the parameter that sets how much noise the quantized gradient carries.
> - $\varepsilon$ — the target accuracy the parallel quantized stochastic gradient descent is measured against.
> - $G$ — the bound on the second moment of the stochastic gradient: the square of the constant $G_{\mathrm{sg}}$ of [[The stochastic gradient has bounded second moment]], so that $\mathbb{E}\lVert g \rVert^2 \le G$ at every parameter.
> - $N_{\mathrm{w}}$ — the number of workers that run the parallel quantized stochastic gradient descent; in the source's experiments the number of workers is the number of GPUs, 8 to 16 (Section 5).
> - $T$ — the number of iterations of the parallel quantized stochastic gradient descent.
> - $N$ — the number of steps on which the stopping time of the non-convex bound is supported.
> - $\gamma$ — the constant of the smoothness of the objective in the step size of the source's theorems, $\eta = 1/(U + \sqrt{N_{\mathrm{w}}}/\gamma)$ in the source's own notation.
> - $Q_s$ — the stochastic quantization with $s$ levels: the map that replaces each coordinate of a gradient by a random level of the gradient norm.
> - $\widetilde g$ — the quantized stochastic gradient: the output of $Q_s$ on a stochastic gradient.

## Proof

The source proves Lemma 3.1 in its Appendix A: the expectation of the quantized coordinate equals the original one, and the variance bound follows from the bound on the second moment of the scaled coordinate, with the two inequalities on the probability of the upper level (it is at most one, and at most the product of the coordinate's fraction and the number of levels) in the source's own notation. Theorems 3.4 and 3.5 are stated without proof in this paper; the full version of the paper (the source's reference [4]) carries the complete proofs (Section 6).

## Remarks

- The theorem is about the abstract quantization and the SGD iteration of [[Stochastic gradient descent (definition)]]: no momentum, no adaptive step and no clipping. The source's experiments use deep networks with non-convex objectives, and the implementations there use buckets of fixed size and scale by the maximum value of the gradient rather than its norm (Section 4).
- The variance bound is worst case over all gradient vectors of a given norm. It says nothing about whether a particular network's gradients carry that much quantization noise; the source's own reading is that the added noise is a source of zero-mean noise that happens to be harmless (Section 5).
- The bound is a guarantee on the excess risk or on the gradient norm, not on the accuracy of the trained network; the source's experiments report accuracy and the two are not the same quantity.
- The source writes the parameters as `x`, the number of workers as `K`, the second-moment bound as `B` and the number of quantization levels as `s`; this note writes $\theta$, $N_{\mathrm{w}}$, $G$ and $s$, because the wiki reserves $K$ for the kernel and $B$ for the batch size.
- The sparsity part of Lemma 3.1 (iii), $\mathbb{E}\lVert Q_s(g) \rVert_0 \le s(s + \sqrt{p})$, is the other half of the reason quantization saves communication: the encoded message lists only the non-zero coordinates and the distances between them.