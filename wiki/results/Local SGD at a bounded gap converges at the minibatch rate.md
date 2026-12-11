---
type: result
summary: On a smooth strongly convex objective, averaging the iterates of parallel workers reaches the suboptimality of minibatch SGD with the same number of gradient evaluations, at a gap of up to the square root of the steps per worker.
rigor: proved
kind: theorem
provenance: published
source: "[[stich2019local]]"
locator: "Theorem 2.2 and Section 2.2"
review: draft
assumes: ["[[Local SGD (definition)]]", "[[Lipschitz gradient of the training objective]]", "[[Strong convexity of the training objective]]", "[[Bounded variance of the stochastic gradient]]", "[[The stochastic gradient has bounded second moment]]", "[[Every worker samples from one training set]]"]
independent-of: [target, architecture, initialization, regime]
quantity: "[[Suboptimality of an iterate]]"
about: "[[Local SGD and federated averaging]]"
---

Let the training objective $\mathcal{L}$ be $U$-smooth and $\mu$-strongly convex. Every worker's stochastic gradient $g^k_t$ is unbiased with variance at most $\nu^2$ and second moment at most $G_{\mathrm{sg}}^2$, and all workers sample from the same training set. Run [[Local SGD (definition)|local SGD]] with $J$ workers for $T$ steps at a gap of at most $h$, with the learning rates $\eta_t = 4/[\mu(a+t)]$ and a shift $a > \max\{16 U/\mu, h\}$. Let $\hat\theta_T$ be the average of the iterates over both the workers and the steps, weighted by $w_t = (a+t)^2$, and let $S_T = \sum_{t=0}^{T-1} w_t \ge T^3/3$. Then

$$
\mathbb{E}\, \mathcal{L}(\hat\theta_T) - \mathcal{L}^\star
\le \frac{\mu a^3}{2 S_T} \lVert \theta_0 - \theta^\star \rVert^2
+ \frac{4T(T+2a)}{\mu J S_T} \nu^2
+ \frac{256 T}{\mu^2 S_T} G_{\mathrm{sg}}^2 h^2 U ,
$$

where $\theta^\star$ is a minimizer of $\mathcal{L}$, $\theta_0$ the common initialization and $a$ the shift of the learning-rate sequence.

The bound has the rate of minibatch SGD in the number of gradient evaluations: with $T$ large and $\nu > 0$ the variance term dominates, and the suboptimality falls as $O(1/(J T B))$ for a minibatch size $B$ per worker, so the run has a linear speedup in both $J$ and $B$. Keeping that speedup needs $h = O(\sqrt{T/(J B)})$, so local SGD communicates $O(\sqrt{T/(J B)})$ times less often than minibatch SGD without losing its rate.

```quote
Theorem 2.2 . Let $f$ be $L$-smooth and $\mu$-strongly convex, $\E_{i}\left\lVert\nabla f_{i}(\mathbf{x}_{t}^{k})-\nabla f(\mathbf{x}_{t}^{k})\right\rVert^{2}\leq\sigma^{2}$, $\E_{i}\left\lVert\nabla f_{i}(\mathbf{x}_{t}^{k})\right\rVert^{2}\leq G^{2}$, for $t=0,\dots,T-1$, where $\{\mathbf{x}_{t}^{k}\}_{t=0}^{T}$ for $k\in[K]$ are generated according to (4) with $\operatorname{gap}(\mathcal{I}_{T})\leq H$ and for stepsizes $\eta_{t}=\frac{4}{\mu(a+t)}$ with shift parameter $a>\max\{16\kappa,H\}$, for $\kappa=\frac{L}{\mu}$. Then

$\displaystyle\E f(\hat{\mathbf{x}}_{T})-f^{\star}\leq\frac{\mu a^{3}}{2S_{T}}\left\lVert\mathbf{x}_{0}-\mathbf{x}^{\star}\right\rVert^{2}+\frac{4T(T+2a)}{\mu KS_{T}}\sigma^{2}+\frac{256T}{\mu^{2}S_{T}}G^{2}H^{2}L\,,$

(5)

where $\hat{\mathbf{x}}_{T}=\frac{1}{KS_{T}}\sum_{k=1}^{K}\sum_{t=0}^{T-1}w_{t}\mathbf{x}_{t}^{k}$, for $w_{t}=(a+t)^{2}$ and $S_{T}=\sum_{t=0}^{T-1}w_{t}\geq\frac{1}{3}T^{3}$. [...]

It needs to hold $H=O(\sqrt{T/(Kb)})$ to get the linear speedup. This yields a reduction of the number of communication rounds by a factor $O(\sqrt{T/(Kb)})$ compared to parallel mini-batch SGD without hurting the convergence rate.
```

> [!notation]
> - $a$ — the shift of the learning-rate sequence: the sequence is $\eta_t = 4/[\mu(a+t)]$.

## Proof

In the source, by a perturbed-iterate argument: the average of the workers' iterates behaves like minibatch SGD with $J$ times the batch size, up to the deviation of each worker's iterate from that average, which the gap bounds. Lemma 3.1 bounds the progress of the average, Lemma 3.2 bounds the variance of the averaged stochastic gradient by $\nu^2/J$, Lemma 3.3 bounds the deviation by $4\eta_t^2 G_{\mathrm{sg}}^2 h^2$, and Lemma 3.4 turns the resulting recursion into the bound above.

## Remarks

- The source writes the objective as `f`, its minimum as `f^\star`, the smoothness and strong convexity constants as `L` and `\mu`, the number of workers as `K`, the gap as `H`, the variance as `\sigma^2` and the gradient bound as `G`. This wiki writes $\mathcal{L}$, $\mathcal{L}^\star$, $U$, $\mu$, $J$, $h$, $\nu^2$ and $G_{\mathrm{sg}}$: $L$ is the depth of a network, $H$ is the Hessian, $\sigma$ is the standard deviation of the label noise, and $K$ is a kernel.
- The proof's variance bound takes each worker's gradient to be an unbiased estimate of the gradient of the same objective. The source states the workers' sampling explicitly and does not treat the case in which the workers' local objectives differ; that case is the subject of [[woodworth2020minibatch]].
- The rate is for strongly convex objectives. The source states it for exactly this class and does not claim it for the non-convex objectives of deep networks.
- The source's Corollary 2.3 gives the asymptotic form, in which the terms in $1/T^2$ and $1/T^3$ are kept; the statement above quotes the finite-$T$ bound that the corollary is derived from.
