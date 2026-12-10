---
type: definition
kind: object
aliases: [Hidden manifold dataset, HMM dataset]
summary: "A generative model of structured data: Gaussian latents are mapped through a feature matrix and a non-linearity into high-dimensional inputs on a lower-dimensional manifold, and the labels depend on the latent coordinates alone."
axis: [data, target]
source: "[[goldt2020hidden]]"
locator: "Section II, Eqs. (4) and (5)"
models: ["[[Hidden manifold model]]"]
review: draft
---

A **hidden manifold model** generates a data set of $n$ inputs in $\mathbb{R}^d$ from $D$ latent coordinates per example. Draw a feature matrix $F \in \mathbb{R}^{D \times d}$ whose rows span a $D$-dimensional subspace of the input space, and $n$ latent vectors $q^\mu$ with i.i.d. standard normal components. The $\mu$-th input is

$$x^\mu = \varphi\!\left(\frac{F^\top q^\mu}{\sqrt{D}}\right),$$

where $\varphi$ acts component-wise and folds the subspace into a $D$-dimensional manifold in $\mathbb{R}^d$. The labels come from a fixed teacher network acting on the latent coordinates alone,

$$y^\mu = \sum_{m=1}^{M} v_m^\star\, \tilde{g}\!\left(\frac{{w_m^\star}^\top q^\mu}{\sqrt{D}}\right),$$

with a two-layer teacher of $M$ hidden units, hidden weights ${w_m^\star} \in \mathbb{R}^D$ and output weights $v_m^\star$. A student sees the inputs $x^\mu$ but never the latents $q^\mu$.

```quote
We now introduce a new generative probabilistic model for structured data sets with correlations. [...] Next we draw $P$ vectors ${\bm{c}}_{\mu}$ with random i.i.d. components drawn from the normal distribution with mean zero and unit variance [...] The vector ${\bm{c}}_{\mu}$ gives the coordinates of the $\mu$th input on the lower-dimensional manifold spanned by the feature vectors in ${\bm{F}}$. [...] where $f$ is a non-linear function acting component-wise. In this model, the “world” of the data on which the true label can depend is a $D$-dimensional manifold, which is obtained from the linear span of ${\bm{F}}$ through a “folding” process induced by the nonlinear function $f$.
```

> [!notation]
> - $\mu$ — the index of a training example.
> - $D$ — the latent dimension: the dimension of the manifold the inputs lie on, with $D < d$. The source writes it `D` and the ratio $\delta = D/d$.
> - $F$ — the feature matrix of the generator, in $\mathbb{R}^{D \times d}$: its rows are the directions of the latent subspace in the input space. The source writes it `F` as a `D × N` matrix; this is the same matrix.
> - $q^\mu$ — the latent representation of example $\mu$, a vector in $\mathbb{R}^D$ with i.i.d. standard normal components; the source writes it `c_μ`.
> - $\tilde{g}$ — the activation function of the teacher.
> - $w_m^\star$ — the hidden weight vector of the $m$-th teacher unit.
> - $v_m^\star$ — the output weight of the $m$-th teacher unit.
> - $M$ — the number of hidden units of the teacher.
> - $\delta$ — the ratio of latent to input dimension, $D/d$; the source writes it `δ`.

## Remarks

- The two ingredients the source names are the low dimension of the inputs and the dependence of the labels on the manifold position: the labels depend on $q^\mu$, not on $x^\mu$, so the label is not any function of the input that the student can fit ([[goldt2020hidden]], Section VI).
- The structure is that of a single-layer generator: the source notes that the same data structure arises in a variational autoencoder or a generative adversarial network with a single layer, where the matrix of latents is the random input, $F$ the learned features and $\varphi$ the output activation ([[goldt2020hidden]], Section II).
- $F$ need not be random: the source's analysis holds for any $F$ that satisfies its balance condition and its normalisation, Eq. (13) of the source, which fixes the row norms of $F$, including deterministic Hadamard and Fourier matrices ([[goldt2020hidden]], Sections II and III.1).
- [[gerace2021generalisation]] study the same dataset with the feature matrix written transposed, a single teacher direction in place of the two-layer teacher, and their own letters for the symbols above; the two are the same model, and this note follows the notation of the source that named it.
- The manifold is linear before folding and curved only through $\varphi$; a manifold that is curved in the input space itself, as the [[Manifold hypothesis]] describes natural data, is outside the model.

## See also

- [[Hidden manifold model]] — the model system this definition introduces.
- [[Manifold hypothesis (definition)]] — the claim about natural data that the model stands in for.
- [[Teacher-student setup (definition)]] — the setup the labels of the model come from.