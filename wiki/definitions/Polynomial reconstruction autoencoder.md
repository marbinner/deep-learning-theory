---
type: definition
kind: procedure
summary: An encoder and decoder that reconstruct observations exactly, with a polynomial decoder and an encoder whose image has non-empty interior.
axis: [architecture, algorithm]
source: "[[ahuja2023interventional]]"
locator: "Section 3, Eq. (3), and Constraint 4.3"
review: draft
---

A **polynomial reconstruction autoencoder** in a [[Causal representation model (definition)|causal representation model]] is a pair of an encoder $\psi : \mathbb{R}^d \to \mathbb{R}^r$ and a decoder $h : \mathbb{R}^r \to \mathbb{R}^d$ such that

$$h \circ \psi(x) = x \qquad \text{for every } x \in \mathcal{X} \cup \mathcal{X}^{(i)},$$

where $h$ is a polynomial of finite degree $q$ in the coordinates of its input, the same degree as the decoder $g$ of the causal representation model, and the interior of the image $\psi(\mathcal{X} \cup \mathcal{X}^{(i)})$ is a non-empty subset of $\mathbb{R}^r$.

```quote
The goal of causal representation learning is provable representation identification, i.e. to learn an encoder function, which takes in the observation $x$ as input and provably output its underlying true latent $z$. In practice, such an encoder is often learned via solving a reconstruction identity, $\displaystyle h\circ f(x)=x\qquad\forall x\in\mathcal{X}\cup\mathcal{X}^{(i)},$ (3) where $f:\mathbb{R}^{n}\rightarrow\mathbb{R}^{d}$ and $h:\mathbb{R}^{d}\rightarrow\mathbb{R}^{n}$ are a pair of encoder and decoder, which need to jointly satisfy Eq. 3. [...] The learned decoder $h$ is a polynomial of degree $p$ and it is determined by its corresponding coefficient matrix $H$ as follows, $$h(z)=H[1,z,z\bar{\otimes}z,\cdots,\underbrace{z\bar{\otimes}\cdots\bar{\otimes}\;z}_{p\;\text{times}}]^{\top}\qquad\forall z\in\mathbb{R}^{d},$$ where $\bar{\otimes}$ represents the Kronecker product with all distinct entries. The interior of the image of the encoder $f(\mathcal{X}\cup\mathcal{X}^{(i)})$ is a non-empty subset of $\mathbb{R}^{d}$.
```

> [!notation]
> - $q$ — the degree of the polynomial decoder $h$.

## Remarks

The definition fixes two parts of the setup: the decoder $h$ belongs to the polynomial class (`architecture`), and the pair satisfies the reconstruction identity with an encoder whose image has non-empty interior (`algorithm`). The source states the reconstruction identity in Eq. (3) and the two constraints on the learned decoder and encoder in Constraint 4.3. It writes the polynomial degree as `p`, which this wiki writes $q$.

The source calls the pair $(f, h)$ the autoencoder and calls `f` the encoder; this note writes the encoder $\psi$ and the decoder $h$. Constraint 4.3 writes the degree of $h$ as `p`, the same symbol that Assumption 4.2 gives the degree of the decoder $g$. The definition is of the estimator, not of an optimization objective: it says what equation the pair solves, not how it is found.
