---
type: paper
title: "In-Context Learning as Geometry-Aware Gradient Descent"
authors: [Kartik Tandon, Tanishq Bhatia, Juan Cervino, Navid Azizan]
year: 2026
venue: "arXiv preprint"
arxiv: "2612.10026"
summary: "Shows that a softmax transformer layer with prompt-independent weights implements normalized heat-kernel descent on the in-context loss, and that trained single-layer transformers on three manifolds match one step of that descent."
review: draft
---

## What it shows

- Constructs key, query and value matrices, depending only on a diffusion time $t$ and learning rates and not on the prompt, such that each layer of a softmax transformer with a bilinear feed-forward layer performs one step of normalized heat-kernel descent on the in-context mean squared error: the attention weights are the heat kernel at time $t$ normalized over the context, and the update divides the descent direction by the empirical kernel density (Theorem 8).
- Shows that under a Gaussian label model whose covariance is the density-normalized heat kernel, the iteration of that theorem converges to the Bayes-optimal predictor for every constant learning rate in $(0, 2)$ (Corollary 9).
- For tokens on a closed Riemannian manifold, constructs a platonic transformer whose attention activation is the intrinsic heat kernel and shows each of its layers implements one step of gradient descent in the diffusion space of the manifold at time $t$ (Lemma 13).
- Bounds the error of an $L$-layer softmax transformer against the intrinsic descent it tracks by $\varepsilon_t\,\bar e_L\big(\prod_{\ell}(1+r_\ell)-1\big)$, with $\varepsilon_t = O(t \log^2(1/t))$ from the relative estimate and a further term of order $t$ carrying the manifold's volume, uniformly over queries, labels, depths and learning rates, once the effective number of neighbours $n t^{m/2}$ exceeds a logarithmic factor (Theorem 19).
- Shows the empirical descent direction of a context drawn from the manifold converges to the population one at the rate $O_{\mathbb{P}}(n^{-1/2})$ in the Hilbert–Schmidt norm (Theorem 21, Corollary 22).
- Shows a single softmax layer with the constructed weights is a consistent in-context estimator of the target at the query, with an error governed by the intrinsic dimension $d_{\mathrm{int}}$: balancing the geometric and smoothing biases against the sampling error at $t \asymp n^{-2/(d_{\mathrm{int}}+4)}$ gives a rate of order $n^{-2/(d_{\mathrm{int}}+4)}$ (Theorem 23).
- Trains single-layer transformers with softmax, linear, SiLU and ReLU attention on in-context Gaussian-process regression over a flat torus, a sphere and the rotation group of three-dimensional space: only the softmax layer reaches the error of one step of normalized intrinsic heat-kernel gradient descent, and after $10{,}000$ steps its query–key product is at relative distance $1.6\%$ ($0.013$–$0.020$), $0.8\%$ ($0.005$–$0.011$) and $5.5\%$ ($0.046$–$0.072$) of the weights of Theorem 8 on the three manifolds, against permutation nulls of $96.9\%$, $94.7\%$ and $99.2\%$; its attention is within total variation $0.03$ on the torus (Figure 1(a)) and $0.02$ and $0.07$ on the sphere and $\mathrm{SO}(3)$ (Figure 5) of the intrinsic heat kernel, while linear and ReLU attention stay at $0.76$ and $0.56$ on the torus (Figures 2, 4 and 6). Figure 1(b) reports $1.3\%$ for the torus, the distance of that figure's single trained matrix.
- Trains two- and four-layer softmax transformers: two layers are well below two steps of intrinsic descent on all three manifolds and four layers are below or level with four steps, and both keep improving from $K = 64$ to $K = 256$ (Figure 3).

> [!notation]
> - $d_{\mathrm{int}}$ — the intrinsic dimension of the data manifold: the dimension $m$ of the source. The wiki reserves $m$ for a hidden width.
> - $\mathrm{SO}(3)$ — the rotation group of three-dimensional space, embedded in $\mathbb{R}^{9}$: the third of the source's three experimental manifolds. The source writes it `\mathrm{SO}(3)`.
> - $\mathcal{M}$ — the data manifold the approximation results are stated on: the closed Riemannian manifold of intrinsic dimension $d_{\mathrm{int}}$ that the inputs lie on.
> - $\mathrm{vol}(\mathcal{M})$ — the volume of the manifold: its total Riemannian volume, which enters the second term of the bound of Theorem 19.
> - $A$ — the constant of the source's setup that fixes the per-layer error: Theorem 19 takes $A^2 \geq \frac{5}{2}(d_{\mathrm{int}}+2)$, and $\tau_2$ depends on it.
> - $\mathrm{cA}$ — the constant of the source's relative comparison of Lemma 14, which enters the per-layer error $\varepsilon_t$; the source writes it `C_{A}`.
> - $\mathrm{cP}$ — the constant of Proposition 18, which is the second term of $\varepsilon_t$; the source writes it `C^{\prime\prime}`.
> - $\mathrm{cM}$ — the covering constant of the manifold, the source's `C_{\mathcal{M}}`: the manifold is coverable by at most this constant times the $d_{\mathrm{int}}$-th power of the reciprocal of a radius, in ambient balls of that radius centred on points of the manifold, for every such radius up to $1$; it is at least $1$.
> - $\varepsilon_t$ — the per-layer error of Theorem 19 at diffusion time $t$: the factor $2\,\mathrm{cA}\, t \log^2(1/t) + 32\,\mathrm{vol}(\mathcal{M})\, \mathrm{cP}\, t$ that multiplies the residual in the bound of Theorem 19.
> - $\bar{e}_L$ — the largest residual of the intrinsic transformer over the first $L$ layers, which the bound of Theorem 19 multiplies. The source writes it `\bar{e}_{L}`.
> - $r_\ell$ — the learning rate of layer $\ell$ in the bound of Theorem 19: the step size the compound factor $\prod_\ell(1+r_\ell)-1$ is a product over.
> - $\tau_2$ — the upper bound on the diffusion time of Theorem 19: a constant depending only on the manifold and on $A$. The source writes it `t_{2}`.

## Limits

- The transformer whose weights the theorem constructs is a specific architecture — softmax attention over a tokenization with a constant row, a norm row and a label row, and a bilinear feed-forward layer that supplies the norm row — following the setup of Sun et al. 2025, which the source cites; the experiments supply the norm coordinates directly, so the models are attention layers only.
- The approximation results hold for a closed, smoothly embedded manifold with positive reach and injectivity radius, at a small diffusion time $t$ and a context large enough that $n t^{d_{\mathrm{int}}/2}$ exceeds a logarithmic factor; the bounds carry the constants of the manifold $\mathrm{cA}$, $\mathrm{cP}$, $\mathrm{cM}$ and $\tau_2$, and the paper reports no values of them for the experimental manifolds.
- The experiments are on three synthetic manifolds with Gaussian-process labels at one prior time per manifold; each depth is a single training run, and the deeper models were still improving after 50,000 steps.
- The paper does not test language models or text. Its own reading of its evidence is that the trained softmax transformer performs in-context regression through normalized heat-kernel descent, which it states as an indication from the convergence of the weights and of the attention, not as a proved identification of the mechanism.