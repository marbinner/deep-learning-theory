---
type: definition
kind: object
axis: architecture
summary: A complete inner-product space of functions on which evaluation at every point is bounded, so that its inner product reproduces the values of its elements.
source: "[[manton2015primer]]"
locator: "Definitions 4.2.1 and 4.2.2"
review: draft
---

Let $\mathcal{X}$ be a set and $\mathcal{H}$ a vector space of functions $f \colon \mathcal{X} \to \mathbb{R}$ with an inner product $\langle \cdot, \cdot \rangle_{\mathcal{H}}$ and the norm $\lVert f \rVert_{\mathcal{H}} = \langle f, f \rangle_{\mathcal{H}}^{1/2}$. Then $\mathcal{H}$ is a **reproducing kernel Hilbert space** if it is complete and, for every $x \in \mathcal{X}$, the evaluation functional $f \mapsto f(x)$ is bounded: there is a constant $c_x$ with $|f(x)| \le c_x \lVert f \rVert_{\mathcal{H}}$ for all $f \in \mathcal{H}$.

Its **reproducing kernel** is the function $K \colon \mathcal{X} \times \mathcal{X} \to \mathbb{R}$ that satisfies

$$\langle f, K(x, \cdot) \rangle_{\mathcal{H}} = f(x) \qquad \text{for all } f \in \mathcal{H} \text{ and } x \in \mathcal{X},$$

where $K(x, \cdot)$ is the function $x' \mapsto K(x, x')$, which lies in $\mathcal{H}$. The kernel exists and is unique, and the space is the function class in which [[Kernel methods|kernel methods]] work: every $f \in \mathcal{H}$ is a limit of finite combinations of the functions $K(x, \cdot)$.

```quote
Let $X$ be an arbitrary set and denote by $\mathbb{R}^{X}$ the vector space of all functions $f\colon X\rightarrow\mathbb{R}$ equipped with pointwise operations. A subspace $V\subset\mathbb{R}^{X}$ endowed with an inner product is a reproducing kernel Hilbert space (RKHS) if $V$ is complete and, for every $x\in X$, the evaluation functional $f\mapsto f(x)=l_{x}(f)$ on $V$ is bounded.
```

> [!notation]
> - $c_x$ — the norm of the evaluation functional at $x$: the smallest constant with $|f(x)| \le c_x \lVert f \rVert_{\mathcal{H}}$ for all $f \in \mathcal{H}$.
> - $\Phi$ — the feature map of the kernel: a map into a Hilbert space with $K(x, x') = \langle \Phi(x), \Phi(x') \rangle$.

## Remarks

- The space and its kernel determine each other. The kernel of a space is symmetric and positive semi-definite, and by the [[Every positive semi-definite kernel is the kernel of a unique reproducing kernel Hilbert space|Moore–Aronszajn theorem]] every symmetric positive semi-definite function is the kernel of exactly one reproducing kernel Hilbert space. This is why the wiki can speak of *the* reproducing kernel Hilbert space $\mathcal{H}$ of a kernel $K$.
- A kernel is positive semi-definite if every matrix $(K(x_i, x_j))_{ij}$ of its values on a finite set of points is positive semi-definite. The source states this condition in Section 4.4 and notes that the literature also calls such functions positive definite.
- When the kernel is written with a feature map, $K(x, x') = \langle \Phi(x), \Phi(x') \rangle$, the space $\mathcal{H}$ is, up to an isometry, the completion of the span of the vectors $\Phi(x)$, and the function $f$ is $f(x) = \langle w, \Phi(x) \rangle$ for the element $w$ of that completion that corresponds to it ([[manton2015primer]], Section 5.1). The [[Gaussian-kernel RKHS]] is the example in which $K$ is the Gaussian kernel, and the [[Random features model (definition)|random features model]] is its finite-dimensional approximation.
- The evaluation functional is bounded exactly when the kernel exists: by the Riesz representation theorem, a bounded linear functional on a Hilbert space is an inner product with one element, and that element is $K(x, \cdot)$. The source makes this argument in the introduction of Chapter 4.
- The source writes `V` for the space, `X` for the index set and `l_{x}` for the evaluation functional; this note writes $\mathcal{H}$, $\mathcal{X}$ and names the functional in words. The source requires the evaluation functionals to be bounded rather than continuous and notes that for linear functionals the two are equivalent.
- The space is a condition on the function class and not on the data: the definition says nothing about a distribution over $\mathcal{X}$, a target or an algorithm.
