---
type: definition
kind: object
summary: A transformation that splits the coordinates at an index, transforms the first part elementwise with constant parameters and each later coordinate by a strictly monotone function of that coordinate whose parameters depend on the first part.
axis: architecture
source: "[[papamakarios2021normalizing]]"
locator: "Sections 3.1 and 3.1.2, Eqs. (29) and (42)–(45)"
uses: ["[[Normalizing flow]]"]
review: draft
---

A **coupling layer** is a transformation of $\mathbb{R}^d$ that splits the coordinates at an index $\kappa$ and transforms every coordinate elementwise, with parameters that are constants for the first $\kappa$ coordinates and functions of the first $\kappa$ coordinates for the rest:

$$x_i = \psi(z_i; h_i) \quad \text{for every } i, \qquad (h_1, \dots, h_\kappa) \text{ constant}, \qquad (h_{\kappa+1}, \dots, h_d) = F(z_{\le \kappa}).$$

Here $F$ is the **conditioner**, an arbitrary function of the first $\kappa$ coordinates, and $\psi$ is the **transformer**, a strictly monotonic function of its first argument for every value of its parameters, and therefore invertible. In the common implementation the transformers of the first $\kappa$ coordinates are the identity, so those coordinates are kept unchanged.

The inverse has the same form, with $\psi^{-1}$ in place of $\psi$: the parameters of the first $\kappa$ coordinates are constants, and those of the rest are computed from the first $\kappa$ coordinates of $z$, which the inverses of the first $\kappa$ coordinates give. Sampling and density evaluation therefore cost the same. The Jacobian is block lower triangular: its diagonal entries are the derivatives $\partial\psi(z_i; h_i)/\partial z_i$ of the transformers, and the entries below the first block are the derivatives of the parameters of the second part with respect to the first coordinates. Its determinant is the product of those diagonal entries, one derivative per coordinate, and in the common implementation the first block is the identity matrix, so the product runs over the $d - \kappa$ transformed coordinates only.

> [!notation]
> - $\kappa$ — the index at which a coupling layer splits the coordinates: the first $\kappa$ are transformed with constant parameters and the rest with parameters computed from the first $\kappa$.
> - $\psi$ — the transformer: a function of one coordinate and of the parameters $h_i$, strictly monotonic in the coordinate and therefore invertible.
> - $h$ — the parameters of a transformer, one vector per coordinate: $h_i$ belongs to the transformer of coordinate $i$.
> - $F$ — the conditioner: the function that computes the parameters of the transformers of the last $d-\kappa$ coordinates from the first $\kappa$.

```quote
This can be easily implemented using an arbitrary function approximator $F$ (such as a neural network) as follows:

$$\begin{split}({\bm{h}}_{1},\ldots,{\bm{h}}_{d})&=\text{constants, either fixed or estimated}\\
({\bm{h}}_{d+1},\ldots,{\bm{h}}_{D})&=F({\mathbf{z}}_{\leq d}).\end{split}$$

(42)

In other words, the coupling layer splits ${\mathbf{z}}$ into two parts such that ${\mathbf{z}}=[{\mathbf{z}}_{\leq d},{\mathbf{z}}_{>d}]$. The first part is transformed elementwise independently of other dimensions. The second part is transformed elementwise in a way that depends on the first part. We can also think of the coupling layer as implementing an aggressive masking strategy that allows only $({\bm{h}}_{d+1},\ldots,{\bm{h}}_{D})$ to depend only on ${\mathbf{z}}_{\leq d}$.

[...]

Common implementations of coupling layers fix the transformers $\tau(\cdot;{\bm{h}}_{1}),\ldots,\tau(\cdot;{\bm{h}}_{D})$ to the identity function. In this case, the transformation can be written as follows:

$$\begin{split}{\mathbf{z}}^{\prime}_{\leq d}&={\mathbf{z}}_{\leq d}\\
({\bm{h}}_{d+1},\ldots,{\bm{h}}_{D})&=F({\mathbf{z}}_{\leq d})\\
{\mathbf{z}}^{\prime}_{i}&=\tau({\mathbf{z}}_{i};{\bm{h}}_{i})\text{ for }i>d.\end{split}$$

(43)

In turn, the inverse transformation is straightforward, given by:

$$\begin{split}{\mathbf{z}}_{\leq d}&={\mathbf{z}}^{\prime}_{\leq d}\\
({\bm{h}}_{d+1},\ldots,{\bm{h}}_{D})&=F({\mathbf{z}}_{\leq d})\\
{\mathbf{z}}_{i}&=\tau^{-1}({\mathbf{z}}^{\prime}_{i};{\bm{h}}_{i})\text{ for }i>d.\end{split}$$

(44)

These are illustrated in Figure 5.
Like all autoregressive flows, the Jacobian of the transformation is lower triangular, but in addition it has the following special structure:

$$J_{f_{{\bm{\phi}}}}=\begin{bmatrix}{\mathbf{I}}&\mathbf{0}\\
{\mathbf{A}}&{\mathbf{D}}\\
\end{bmatrix},$$

(45)

where ${\mathbf{I}}$ is the $d\times d$ identity matrix, $\mathbf{0}$ is the $d\times(D-d)$ zero matrix, ${\mathbf{A}}$ is a $(D-d)\times d$ full matrix, and ${\mathbf{D}}$ is a $(D-d)\times(D-d)$ diagonal matrix. The Jacobian determinant is simply the product of the diagonal elements of ${\mathbf{D}}$, which are equal to the derivatives of the transformers $\tau(\cdot;{\bm{h}}_{d+1}),\ldots,\tau(\cdot;{\bm{h}}_{D})$.
```

## Remarks

- The source writes the split index as `d` and the dimension as `D`; this note writes the index $\kappa$ and the dimension $d$, because $d$ is the input dimension throughout the wiki, and writes the transformer as $\psi$ rather than as the source's `tau`. The source's `z` and `z'` are the input and output of the layer, which this note writes $z$ and $x$.
- The transformers of the first $\kappa$ coordinates are called constants "either fixed or estimated" (Eq. (42)): they are free of the input, but they may be learned. Only in the common implementation are they the identity, and only then is the first part of the input kept unchanged.
- A coupling layer is one step of a flow, not a flow by itself: several of them are composed, with a permutation of the coordinates between successive layers, so that every coordinate is transformed and every coordinate interacts with the others. The survey says this and calls the composition the way to increase the expressivity of a flow built from coupling layers.
- The conditioner is where the parameters of a layer come from. A coupling layer with a flexible conditioner is still not a universal transformation on its own, because each coordinate after $\kappa$ is transformed with parameters that depend only on the first $\kappa$ coordinates, so it cannot represent every autoregressive transformation. The survey states this and concludes that a single coupling layer is not a universal approximator.