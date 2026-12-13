---
type: result
summary: "A trained single-layer softmax transformer reaches the error of one step of intrinsic heat-kernel descent on the torus, the sphere and SO(3), while linear, SiLU and ReLU attention do not."
rigor: empirical
provenance: published
source: "[[tandon2026context]]"
locator: "Section 3, Figures 1, 2, 4 and 6; Appendices E.1, E.2 and H.1"
assumes: ["[[Inputs uniform on a compact manifold]]", "[[Noiseless labels]]", "[[Paired input and label tokens]]", "[[Squared loss]]"]
uses: ["[[A softmax transformer layer implements normalized heat-kernel descent]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, algorithm, regime]
about: ["[[In-context learning as gradient descent]]", "[[Attention mechanism]]"]
review: draft
---

Single-layer transformers with softmax, linear, SiLU and ReLU attention are trained on in-context Gaussian-process regression over three manifolds — the flat torus $\mathbb{T}^{2}$, the sphere $\mathbb{S}^{2}$ and the rotation group $\mathrm{SO}(3)$ — each prompt carrying $K = 64$ context points and a query drawn from the Riemannian volume, with labels a noiseless joint sample of the Gaussian process whose covariance is the intrinsic heat kernel at a fixed prior time $t_{\mathrm{GP}}$. On every manifold the softmax transformer reaches the error of one step of normalized intrinsic heat-kernel gradient descent, while linear, SiLU and ReLU attention end about $4$ to $6.5$ times higher on the torus and the sphere and $1.5$ to $2.5$ times higher on $\mathrm{SO}(3)$. The source counts the runs that did not train in each panel of Figure 2 — $1$ SiLU and $4$ ReLU on the torus, $6$ ReLU on the sphere and $10$ ReLU on $\mathrm{SO}(3)$ — and states the exclusion of such runs only for Figures 7, 11 and 18.

The trained query–key product of the softmax layer converges, up to attention-equivalent matrices, to the predicted matrix $M_t$ of [[A softmax transformer layer implements normalized heat-kernel descent]]: after $10{,}000$ steps the relative distance $\tilde{d}$ is $1.6\%$ on the torus, $0.8\%$ on the sphere and $5.5\%$ on $\mathrm{SO}(3)$, against $95\%$ to $99\%$ when the entries of the trained matrix are randomly permuted. The trained attention concentrates around the query as the intrinsic heat kernel does: its total-variation distance to the heat kernel is $0.03$ on the torus (Figure 1(a)) and $0.02$ and $0.07$ on the sphere and $\mathrm{SO}(3)$ (Figure 5), against $0.76$ for linear and $0.56$ for ReLU attention on the torus.

```quote
On every manifold, the softmax transformer reaches the error of one step of normalized intrinsic heat-kernel gradient descent, as Theorem 19 predicts for one layer. [...] linear, SiLU and ReLU attention end between about $4$ and $6.5$ times higher than the softmax on the torus and the sphere, and between $1.5$ and $2.5$ times higher on $\mathrm{SO}(3)$. [...] After $10{,}000$ steps, the relative distance $\tilde{d}$ is $1.6\%$ on the torus, $0.8\%$ on the sphere and $5.5\%$ on $\mathrm{SO}(3)$ (mean over $20$ runs), against $97\%$, $95\%$ and $99\%$ when the entries of the trained matrix are randomly permuted [...] On the torus, its total-variation distance to the heat kernel is $0.03$, against $0.76$ for linear and $0.56$ for ReLU attention; on the sphere and $\mathrm{SO}(3)$ it is $0.02$ and $0.07$.
```

> [!notation]
> - $\mathbb{T}^{2}$ — the flat torus $\mathbb{S}^{1} \times \mathbb{S}^{1}$, embedded in $\mathbb{R}^{4}$: the first of the three manifolds the experiments run on.
> - $\mathrm{SO}(3)$ — the rotation group of three-dimensional space, embedded in $\mathbb{R}^{9}$: the third manifold, the most curved of the three.
> - $t_{\mathrm{GP}}$ — the prior time of the Gaussian-process labels: the kernel time of the intrinsic heat kernel that sets the covariance of the labels on each manifold ($2$, $0.5$ and $1$ on the torus, the sphere and $\mathrm{SO}(3)$); the source writes it `t_{\mathrm{GP}}`.
> - $M_t$ — the predicted query–key product at diffusion time $t$: the matrix with $\frac{1}{2t}$ on the diagonal of the embedding block and $-\frac{1}{4t}$ in the entry that multiplies the squared norm, from Theorem 8; the source writes it `M_{t}`.
> - $\tilde{d}$ — the relative distance of the trained query–key product to the predicted matrix $M_t$, up to attention-equivalent matrices and with the time fitted in closed form; $0$ for an exact match and $1$ for no match.

## Method

Empirical. [[tandon2026context]] train single-layer transformers with softmax, linear, SiLU and ReLU attention on in-context Gaussian-process regression over the flat torus $\mathbb{T}^{2} \subset \mathbb{R}^{4}$, the sphere $\mathbb{S}^{2} \subset \mathbb{R}^{3}$ and the rotation group $\mathrm{SO}(3) \subset \mathbb{R}^{9}$. The data are $n = K = 64$ context points and a query drawn uniformly from the Riemannian volume, and the target is a joint sample of the Gaussian process with covariance the intrinsic heat kernel at the prior time ($t_{\mathrm{GP}} = 2$, $0.5$ and $1$ on the three manifolds), with no label noise ([[Noiseless labels]]); the tokens are $(1, \varphi(x), \lVert \varphi(x) \rVert^2, y)$, the input and its label in one token ([[Paired input and label tokens]]), with the constant and norm coordinates supplied directly, so the models are attention layers only. Each of $20$ runs per manifold and activation is trained for $10{,}000$ steps with Adam at learning rate $10^{-3}$ on a batch of $64$ fresh prompts drawn at every step, minimizing the mean squared error at the query token with the [[Squared loss|squared loss]]. The source initializes the weights Kaiming-normal (fan-in) and reports no experiment on that choice. The reference is one step of normalized intrinsic heat-kernel gradient descent from $f_0 = 0$ with kernel time and step size tuned on separate prompts; errors are the query mean squared error as a percentage of the prior variance. The weights are compared with the predicted matrix $M_t$ up to attention-equivalent matrices, and the trained attention with the intrinsic heat kernel in total variation. Details are in Appendix E.2 of the source.

## Remarks

- The match is specific to the softmax: among the four activations that differ only in the attention function, only the softmax layer reaches the error of one step of intrinsic descent, and only its attention concentrates around the query.
- The runs that did not train are named per panel of the source's Figure 2 and are not excluded from its ratio in the caption: $1$ SiLU and $4$ ReLU on the torus, $6$ ReLU on the sphere, $10$ ReLU on $\mathrm{SO}(3)$, out of $20$ runs each. Where the source does exclude them, it says so — Figures 7, 11 and 18, "runs that did not train (final loss above $90\%$ of the prior variance) are left out of the bands" — and the comparison of the four activations in Figure 2 carries no such statement.
- The weights comparison is up to attention-equivalent matrices: many matrices give exactly the same attention, and the plain distance is made up of directions that cannot change the attention. On the part that does, the distance to the predicted weights is $1$–$6\%$ and the fitted times change by $2$–$8\%$.
- The experiments are on three synthetic manifolds with Gaussian-process labels at one prior time per manifold; the source does not test language models or text. Its own reading of its evidence is that the trained model performs the descent, which it states as an indication and not as a proved identification of the mechanism.
- Deeper softmax transformers (two and four layers) are below or level with two and four steps of intrinsic descent, and keep improving from $K = 64$ to $K = 256$ context points, consistent with the softmax normalizing the attention weights so that the effective step size does not depend on the number of context points (Corollary 9).