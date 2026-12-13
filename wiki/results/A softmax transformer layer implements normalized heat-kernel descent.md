---
type: result
summary: "A softmax transformer layer with weights fixed by a diffusion time and learning rates performs one step of normalized heat-kernel descent, and under a Gaussian label model converges to the Bayes-optimal predictor."
rigor: proved
kind: theorem
provenance: published
source: "[[tandon2026context]]"
locator: "Theorem 8 and Corollary 9"
assumes: ["[[Paired input and label tokens]]", "[[Squared loss]]", "[[Gaussian labels given the context points]]"]
independent-of: [initialization, algorithm, regime]
uses: ["[[Kernel gradient descent]]"]
architectures: ["[[Transformers]]"]
about: ["[[In-context learning as gradient descent]]", "[[Attention mechanism]]"]
review: draft
---

Let the $n$ in-context examples $x_1, \dots, x_n$ with labels $y_1, \dots, y_n$ and one query form a prompt $Z$ of [[Paired input and label tokens|paired tokens]] that carries, for every token, the constant $1$, the input $x_i$, its squared norm $\lVert x_i \rVert^2$ and its label $y_i$ — the tokenization of the source, which a bilinear feed-forward layer of the architecture of [[Transformers]] produces (its Proposition 3). Fix a diffusion time $\tau > 0$ and learning rates $r_\ell > 0$, and give each layer $\ell$ the query, key and value matrices that depend only on $\tau$ and $r_\ell$ and not on the prompt: the query matrix has $-\frac{1}{4\tau} I$ on the block that reads the inputs and $-\frac{1}{4\tau}$ in the entry that reads the squared norm; the key matrix has $-2I$ on the input block and $1$ in the entry that reads the constant; and the value matrix is $-r_\ell$ times the outer product that writes into the label coordinate only. Then for every prompt $Z$ and every $\ell \ge 0$, the label coordinate of the query token of the $\ell$-layer transformer equals $-f_{\ell+1}(x_{\text{query}})$, where $f_0 \equiv 0$ and

$$f_{\ell+1}(z) = f_\ell(z) + r_\ell \sum_{i=1}^{n} \bigl(y_i - f_\ell(x_i)\bigr) \, \frac{\mathbb{K}_\tau(z, x_i)}{\sum_{j=1}^{n} \mathbb{K}_\tau(z, x_j)}, \qquad \mathbb{K}_\tau(x, y) = (4\pi \tau)^{-d/2} \, \mathrm{e}^{-\lVert x - y \rVert^2 / (4\tau)},$$

with $d$ the dimension of the space that holds the tokens. Each layer is thus one step of [[Kernel gradient descent|kernel gradient descent]] on the in-context mean squared error with the (unnormalized) heat kernel $\mathbb{K}_\tau$ as the kernel, divided by the empirical kernel density $q_{\tau,n}(z) = \frac{1}{n}\sum_j \mathbb{K}_\tau(z, x_j) > 0$: normalized heat-kernel descent, with a context-adaptive effective learning rate $r_\ell / q_{\tau,n}(z)$. Equivalently, the attention weights of the layer are the normalized Gaussian at time $\tau$: the softmax cancels the prefactor and the column factor $\mathrm{e}^{\lVert x_j \rVert^2 / (4\tau)}$, leaving $P^{(j)}(x_i) = \mathbb{K}_\tau(x_j, x_i) / \sum_k \mathbb{K}_\tau(x_j, x_k)$.

If the context points $x_1, \dots, x_n$ are distinct and the labels, including the query's, are a centred Gaussian vector given the context points $\mathcal{X}$, with covariance $\Sigma_{ij} = \mathrm{e}^{-\lVert z_i - z_j \rVert^2/(4\tau)} / (s(z_i) s(z_j))$ — the density-normalized kernel, the Gaussian without its prefactor, as the source writes it, over the tuple $z_1, \dots, z_{n+1}$ of the context points and the query — then for every constant learning rate $r \in (0, 2)$ the prediction converges as $\ell \to \infty$ to the Bayes-optimal predictor $\mathbb{E}[y_{\text{query}} \mid y_1, \dots, y_n, \mathcal{X}]$.

```quote
These weights depend only on $t$ and $r_{\ell}$, not on the prompt. [...] where $g^{E}_{\ell}:=\frac{1}{n}\sum_{i=1}^{n}(y^{(i)}-f_{\ell}(x^{(i)}))\,\mathbb{K}^{E}_{t}(\cdot,x^{(i)})$ is the Euclidean heat-kernel descent direction and $q_{t,n}(z):=\frac{1}{n}\sum_{j=1}^{n}\mathbb{K}^{E}_{t}(z,x^{(j)})>0$ is the empirical kernel density. [...] Let the context points $x^{(1)},\dots,x^{(n)}$ be distinct, let $s(z):=\sum_{i=1}^{n}e^{-\|z-x^{(i)}\|^{2}/(4t)}$, and suppose that the labels, including the label $y^{(n+1)}$ of the query, satisfy $(y^{(1)},\dots,y^{(n+1)})\mid\mathcal{X}\sim\mathcal{N}(0,\Sigma)$ with $\Sigma_{ab}:=e^{-\|z_{a}-z_{b}\|^{2}/(4t)}/(s(z_{a})\,s(z_{b}))$. [...] Then, for every constant learning rate $r_{\ell}=r\in(0,2)$, the prediction $f_{\ell+1}({x^{\text{query}}})$ of Theorem 8 converges as $\ell\to\infty$ to the Bayes optimal predictor $\mathbb{E}[y^{(n+1)}\mid y^{(1)},\dots,y^{(n)},\mathcal{X}]$ with respect to the in-context loss.
```

> [!notation]
> - $Z$ — the prompt: the matrix of tokens that the layers read, one column per example and the query.
> - $z$ — a point of the space that holds the tokens: the argument of the predictor $f_\ell$.
> - $\tau$ — the diffusion time of the heat kernel: the kernel time that sets the width of the Gaussian attention weights; the source writes it `t`.
> - $r_\ell$ — the learning rate of layer $\ell$: the step size of the descent the layer performs, set by its value matrix.
> - $\mathbb{K}_\tau$ — the Euclidean heat kernel at time $\tau$: $\mathbb{K}_\tau(x, y) = (4\pi \tau)^{-d/2} \mathrm{e}^{-\lVert x - y \rVert^2/(4\tau)}$, the heat kernel of the ambient space; the source writes it `\mathbb{K}^{E}_{t}`.
> - $q_{\tau,n}$ — the empirical kernel density at time $\tau$: the mean of the heat kernel over the context tokens; the source writes it `q_{t,n}`.
> - $P^{(j)}$ — the attention weights of the layer: the normalized Gaussian at time $\tau$ that each token puts on the tokens, $P^{(j)}(x_i) = \mathbb{K}_\tau(x_j, x_i) / \sum_k \mathbb{K}_\tau(x_j, x_k)$.
> - $s(z)$ — the unnormalized kernel sum at $z$: $\sum_i \mathrm{e}^{-\lVert z - x_i \rVert^2/(4\tau)}$, the denominator of the density-normalized kernel of Corollary 9; the source writes it `s(z)`.

## Proof

The source proves Theorem 8 in its Appendix C.1.1 (Theorem 27): the bilinear layer produces the norm row, the constructed query and key matrices turn the score into $-\frac{1}{4\tau}(\lVert x_i - x_j \rVert^2 - \lVert x_j \rVert^2)$, the column factor and the prefactor cancel in the softmax, and an induction over layers shows that the label row carries the residuals $y_i - f_\ell(x_i)$ of the update. Corollary 9 is their Corollary 28: the residuals evolve as $e_{\ell+1} = (I - rP) e_\ell$ with $P$ the normalized Gaussian matrix, and distinctness of the context points makes its Gaussian Gram matrix positive definite, so $P$ has eigenvalues in $(0, 1]$ and for $r \in (0, 2)$ the iteration converges to the posterior mean of the stated Gaussian model.

## Remarks

- The construction needs the token norms: the norm row of the tokenization is what lets the query and key matrices form the squared distance $\lVert x^{(i)} - x^{(j)} \rVert^2$. The source's Proposition 3 produces that row with a bilinear feed-forward layer, and its results need only any layer that gives the attention access to the Euclidean norms.
- The weights are fixed by the diffusion time and the learning rates and not by the prompt, so this is a statement about what the layer computes when given those weights, not about what training finds. The empirical companion is [[A trained softmax layer matches one step of intrinsic heat-kernel descent]].
- The convergence of [[Gaussian labels given the context points]] is specific to that label model, and the rest of the statement — one layer, one step of normalized heat-kernel descent — holds for every prompt and every label. The source calls this the softmax analogue of the Bayes-optimality result of Cheng et al. for the density-normalized kernel, and the admissible step sizes $r \in (0, 2)$ of Corollary 9 do not depend on the prompt; the normalization by the empirical kernel density is what makes the effective learning rate context-adaptive.
- The source states the theorem for tokens in the ambient space, where $d$ is the ambient dimension; its manifold results replace the chordal kernel $\mathbb{K}_\tau$ by the intrinsic heat kernel and are stated in [[In-context regression on a manifold converges at the rate of the intrinsic dimension]].
- The source writes the tokenization with a zero row and a label row and takes the read-out by negation; the layer here is the source's Definition 6, and the tokens are those of its Definition 1 with the norm row of its Proposition 3.