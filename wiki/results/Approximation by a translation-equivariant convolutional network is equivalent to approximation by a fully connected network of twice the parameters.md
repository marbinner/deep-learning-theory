---
type: result
summary: "A fully connected network approximating the first component of a translation-equivariant map on a periodic grid turns into a convolutional network of at most twice the active parameters, and back: the two have equivalent rates."
rigor: proved
kind: theorem
provenance: published
source: "[[petersen2020equivalence]]"
locator: "Theorem 1.1 and Theorem 4.1"
assumes: ["[[Continuous equivariant target between representations of a compact group]]", "[[Convolutional network (definition)]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Let $F$ be a translation-equivariant map from a stack of input channels to a stack of output channels on a $d \times d$ grid with periodic boundaries, in the sense of [[Continuous equivariant target between representations of a compact group]], and let $\Omega$ be a measurable group-invariant set of inputs. For every accuracy $\varepsilon > 0$ and every $p \in (0,\infty]$:

- **Forward (Theorem 4.1).** If a fully connected network $\Phi$ of $L$ layers and $W$ weights approximates the first component of $F$ to accuracy $\varepsilon$ in the $L^p$ norm over $\Omega$, then a convolutional network $\Psi$ of the same $L$ layers and at most $2W$ weights approximates $F$ itself to accuracy $|\mathcal{G}|^{1/p}\,\varepsilon$, for any measurable activation.
- **Backward (Theorem 1.1).** If a convolutional network $\Psi$ of $L$ layers and $W$ weights approximates $F$ to accuracy $\varepsilon$, then a fully connected network $\Phi$ of $L$ layers and at most $d^4 W$ weights approximates the first component of $F$ to accuracy $\varepsilon$.

The construction is explicit in both directions: every neuron becomes a whole channel carrying the same value at every position (forward), and one convolution is an affine-linear map on the flattened input, so it unrolls into a dense matrix with as many free coefficients (backward). Here $\mathcal{G}$ is the finite group of translations of the grid and $|\mathcal{G}|$ its size.

```quote
Let $F:(\mathbb{R}^{d\times d})^{N}\to\mathbb{R}^{d\times d}$ be translation equivariant.
Furthermore, let ${\Omega_{1},\dots,\Omega_{N}\subset\mathbb{R}}$ be measurable, and set
$\Omega:=\Omega_{1}^{d\times d}\times\cdots\times\Omega_{N}^{d\times d}\subset(\mathbb{R}^{d\times d})^{N}.$
Then, the following hold for each $p\in(0,\infty]$, each $\varepsilon>0$, and in fact also for $\varepsilon=0$: [...]
```

> [!notation]
> - $\mathcal{G}$ — the finite group of translations of the grid on which the convolutional networks act; $|\mathcal{G}|$ its size.
> - $F$ — the translation-equivariant map the networks approximate, determined by its first component.
> - $\Phi$ — the fully connected network of the transference.
> - $\Psi$ — the convolutional network of the transference.
> - $\varepsilon$ — the accuracy the approximating network reaches in the $L^p$ norm over the inputs.

## Proof

In the source, Sections 4.1 and 4.2. The forward direction replaces every neuron of $\Phi$ by a channel that carries its value at every position of the grid, which is a translation-equivariant convolutional network of at most twice the weights (Theorem 4.1, whose proof is in the source). The backward direction unrolls one convolution into the affine-linear map on the flattened input it is, with as many free coefficients as the dense matrix it represents, and composes the unrollings (Theorem 1.1 and the discussion of Section 1.1).

## Remarks

- The two directions are an equivalence of rates, not of constants: the parameter counts grow by at most $d^4$ and the error by at most $d^{2/p}$, so a rate of order $\varepsilon$ to a power for one architecture gives a rate of the same exponent for the other, with constants depending on the size of the group and on $p$.
- The equivalence is about translation-equivariant targets only: a map that is not translation equivariant is out of reach of a convolutional network at any size, because every convolutional network with periodic boundaries defines a translation-equivariant map (Section 1.1 of the source).
- The convolutions are periodic (circular): the paper says pooling and zero padding destroy translation equivariance and leaves both out (Section 1.3). The networks of this page's other results use zero padding, which breaks the equivariance the transference needs.
- As an example, the source transfers the fully connected Sobolev rate of its reference [15], of order $\varepsilon$ to a power of the form input dimension over smoothness, to a convolutional network with ReLU (Proposition 4.3); its optimality up to a factor logarithmic in $1/\varepsilon$ holds only under an encodability assumption on the weights that the paper does not state in detail.
- The source notes that Theorem 4.1 also yields a new proof of the universal approximation theorem for convolutional networks (Section 4.2, closing remark).