---
type: result
summary: On a family of distributions that plants a parity of k correlated bits, a two-layer network trained by gradient descent reaches small error, while some member of the family defeats every bounded-norm linear classifier on any embedding.
rigor: proved
kind: theorem
provenance: published
source: "[[daniely2020learning]]"
locator: "Theorems 1 and 2"
models: ["[[Two-layer network]]"]
assumes: ["[[Symmetric initialization of a parity network]]", "[[Sparse parity target with correlated planted bits]]"]
independent-of: [data]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let $n_1$ be the number of input bits and let the family $\mathcal{F}$ hold, for each set $A$ of $k_1$ bits with $k_1$ odd and $k_1 \le n_1/16$, the parity $f_A$ paired with a distribution $\mathcal{D}_A$ that puts half its mass on the uniform cube and half off the planted set. Then for every feature map $\Psi : \mathcal{X} \to [-1,1]^N$ and every weight of norm at most $B_1$, some $\mathcal{D}_A \in \mathcal{F}$ defeats every linear classifier that reads $\Psi$: its best loss is at least $\frac{1}{2} - \frac{\sqrt{N}B_1}{2^{k_1}\sqrt{2}}$, which is within $\frac{\sqrt{N}B_1}{2^{k_1}\sqrt{2}}$ of random error (Theorem 1). Yet for each $\mathcal{D}_A$ with $7 \le k_1 \le O(n_1^{1/10})$, a depth-two ReLU6 network with at least $q = \Omega(k_1^7 \log(k_1/\delta))$ neurons and symmetric initialization, trained by gradient descent on the population loss with the weight penalty, step size $\eta_1 = 1$ and $\lambda_1 = \frac{1}{2}$ on the first step and $\eta_t = \frac{k_1^2}{T\sqrt{q}}$, $\lambda_t \le \frac{k_1}{n_1}$ on every later step, has a step $t \le T$ at which its error is $O\!\bigl(k_1^{10}/q + k_1^8/\sqrt{q} + qk_1/\sqrt{n_1} + k_1^2\sqrt{q}/T\bigr)$ with probability $1 - \delta$ over its initialization (Theorem 2). The separation between the two is exponential in $k_1$.

```quote
Fix some $\Psi:\mathcal{X}\to[-1,1]^{N}$, and define: [...] Then, if $k\leq\frac{n}{16}$, there exists some ${\cal D}_{A}\in{\cal F}$ such that: [...] $L_{{\cal D}_{A}}\left({\cal H}_{\Psi}^{B}\right)\geq\frac{1}{2}-\frac{\sqrt{N}B}{2^{k}\sqrt{2}}$ [...] Then, with probability at least $1-\delta$ over the initialization, there exists $t\leq T$ such that: [...] $L_{{\cal D}_{A}}\left(g^{(t)}\right)\leq O\left(\frac{k^{10}}{q}+\frac{k^{8}}{\sqrt{q}}+\frac{qk}{\sqrt{n}}+\frac{k^{2}\sqrt{q}}{T}\right)$
```

> [!notation]
> - $n_1$ — the number of input bits. Here $n_1$ counts bits, not samples.
> - $N$ — the dimension of the fixed embedding that the linear classifier reads. Here $N$ is an embedding dimension, not a width.
> - $k_1$ — the number of planted bits of the parity. Here $k_1$ is a count of bits, not an index.
> - $q$ — the width of the network. Here $q$ is a width, not a test function.
> - $B_1$ — the bound on the norm of the linear classifier's weight. Here $B_1$ is a norm bound, not a batch size.
> - $\delta$ — the failure probability over the initialization.
> - $\Psi$ — the fixed feature map that the linear classifier reads.
> - $T$ — the number of gradient-descent steps of the statement.

## Proof

The lower bound is Theorem 1 of the source and the upper bound is Theorem 2, proved in Sections 4 and 5. After the first gradient step a subset of the first-layer neurons implements the parity features, because the bits outside the planted set have zero correlation with the label and the bits inside have large correlation; the rest of training, by gradient descent on both layers, keeps those weights close to their value after the first step.

## Remarks

- The separation is against linear methods on *any* embedding of the inputs with bounded norm, so it rules out the kernel and random-features regime, not only the neural tangent kernel.
- The lower bound is existential over the family: for every feature map there is some planted set $A$ on which linear classifiers on it cannot beat random error, not one planted set that defeats every feature map at once; the upper bound then learns every $\mathcal{D}_A \in \mathcal{F}$.
- The distribution is constructed so that the planted bits correlate with the label: half the mass is uniform on the cube, where no single bit carries signal, and the other half sits off the planted set, where the planted bits are fair and carry it. The result is therefore about this family of constructed distributions, not about isotropic data.
- The upper bound trains on the population loss with an explicit weight penalty and the symmetric initialization of [[Symmetric initialization of a parity network]], the step size and penalty follow the schedule of the theorem, and the number of neurons must be at least a power of $k_1$.
- The source writes the number of bits as `n`, the width as `q`, the embedding dimension as `N` and the norm bound as `B`, and the function and classifier classes with script letters. This note keeps `q` and `N` and renames the bits to $n_1$ and $k_1$ and the norm bound to $B_1$, because the wiki reserves $n$, $k$ and $B$.