---
type: result
summary: For a deep linear network the self-consistent equations of dynamical mean-field theory become algebraic matrix equations for the kernel of each layer, which can be solved without sampling.
rigor: heuristic
provenance: published
source: "[[bordelon2022self]]"
locator: "Section 4.1, Eq. (11)"
assumes: ["[[Feature-learning parameterization]]", "[[Infinite width at a fixed feature-learning strength]]", "[[Gradient flow (definition)]]"]
uses: ["[[Feature and gradient kernels]]", "[[The kernels of a wide network obey self-consistent saddle-point equations]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target]
review: draft
---

Let the network be the [[Feature-learning parameterization]] with a linear activation, $\varphi(h)=h$, trained by [[Gradient flow (definition)|gradient flow]] in the limit of [[Infinite width at a fixed feature-learning strength|infinite width at a fixed feature-learning strength]] $\gamma_0$. Then the [[The kernels of a wide network obey self-consistent saddle-point equations|self-consistent equations]] of the [[Feature and gradient kernels|kernels]] close in closed form: no sampling of a single-neuron process is needed.

Write $\Phi^{(l)}$ for the feature kernel of layer $l$, which for a linear activation is the kernel of the pre-activations, $\Phi^{(l)}_{ij}(t,t')=\langle h^{(l)}_i(t)h^{(l)}_j(t')\rangle$, and vectorize each kernel over the $n$ training examples and the time grid, so that it is a matrix. Then

$$\Phi^{(l)}=\bigl(I-\gamma_0^2\mathcal{P}^{(l)}\mathcal{Q}^{(l)}\bigr)^{-1}\bigl[\Phi^{(l-1)}+\gamma_0^2\mathcal{P}^{(l)}G^{(l+1)}\mathcal{P}^{(l)\top}\bigr]\bigl[\bigl(I-\gamma_0^2\mathcal{P}^{(l)}\mathcal{Q}^{(l)}\bigr)^{-1}\bigr]^\top,$$

$$G^{(l)}=\bigl(I-\gamma_0^2\mathcal{Q}^{(l)}\mathcal{P}^{(l)}\bigr)^{-1}\bigl[G^{(l+1)}+\gamma_0^2\mathcal{Q}^{(l)}\Phi^{(l-1)}\mathcal{Q}^{(l)\top}\bigr]\bigl[\bigl(I-\gamma_0^2\mathcal{Q}^{(l)}\mathcal{P}^{(l)}\bigr)^{-1}\bigr]^\top,$$

where $\mathcal{P}^{(l)}$ and $\mathcal{Q}^{(l)}$ are causal integral operators over the time grid, which depend on the response kernels and on the kernels of the layers below and above.

> [!notation]
> - $\mathcal{P}^{(l)}$, $\mathcal{Q}^{(l)}$ — the causal integral operators of layer $l$ that couple the kernel of the layer below and the gradient kernel of the layer above.
> - $T$ — the number of time points on the grid on which the kernels are discretized.

```quote
To describe the result, we first introduce a vectorization notation $\bm{h}^{\ell}=\text{Vec}\{h_{\mu}^{\ell}(t)\}_{\mu\in[P],t\in\mathbb{R}_{+}}$. Likewise we convert kernels $\bm{H}^{\ell}=\text{Mat}\{H^{\ell}_{\mu\alpha}(t,s)\}_{\mu,\alpha\in[P],t,s\in\mathbb{R}_{+}}$ into matrices. The inner product under this vectorization is defined as $\bm{a}\cdot\bm{b}=\int_{0}^{\infty}dt\sum_{\mu=1}^{P}a_{\mu}(t)b_{\mu}(t)$. In a practical computational implementation, the theory would be evaluated on a grid of $T$ time points with discrete time gradient descent, so these kernels $\bm{H}^{\ell}\in\mathbb{R}^{PT\times PT}$ would indeed be matrices of the appropriate size. The fields $\bm{h}^{\ell},\bm{g}^{\ell}$ are linear functionals of independent Gaussian processes $\bm{u}^{\ell},\bm{r}^{\ell}$, giving $(\mathbf{I}-\gamma_{0}^{2}\bm{C}^{\ell}\bm{D}^{\ell})\bm{h}^{\ell}=\bm{u}^{\ell}+\gamma_{0}\bm{C}^{\ell}\bm{r}^{\ell}\ ,\ (\mathbf{I}-\gamma_{0}^{2}\bm{D}^{\ell}\bm{C}^{\ell})\bm{g}^{\ell}=\bm{r}^{\ell}+\gamma_{0}\bm{D}^{\ell}\bm{u}^{\ell}$.

[...]

$\displaystyle=\left<\bm{h}^{\ell}\bm{h}^{\ell\top}\right>=(\mathbf{I}-\gamma_{0}^{2}\bm{C}^{\ell}\bm{D}^{\ell})^{-1}[\bm{H}^{\ell-1}+\gamma_{0}^{2}\bm{C}^{\ell}\bm{G}^{\ell+1}\bm{C}^{\ell\top}]\left[(\mathbf{I}-\gamma_{0}^{2}\bm{C}^{\ell}\bm{D}^{\ell})^{-1}\right]^{\top}$

$\displaystyle\bm{G}^{\ell}$
$\displaystyle=\left<\bm{g}^{\ell}\bm{g}^{\ell\top}\right>=\left(\mathbf{I}-\gamma_{0}^{2}\bm{D}^{\ell}\bm{C}^{\ell}\right)^{-1}\left[\bm{G}^{\ell+1}+\gamma^{2}_{0}\bm{D}^{\ell}\bm{H}^{\ell-1}\bm{D}^{\ell\top}\right]\left[\left(\mathbf{I}-\gamma_{0}^{2}\bm{D}^{\ell}\bm{C}^{\ell}\right)^{-1}\right]^{\top}.$

(11)

Examples of the predictions obtained by solving these systems of equations are provided in Figure 2. We see that these DMFT equations describe kernel evolution for networks of a variety of depths and that the change in each layer’s kernel increases with the depth of the network.


```

## Derivation

In the source, Section 4.1 and Appendix F. With a linear activation the fields of the single-neuron process are linear functionals of the Gaussian processes $u^{(l)}$ and $r^{(l)}$, so their covariances can be eliminated in favour of the kernels, and the saddle-point equations become the two matrix equations above.

## Remarks

- **The two ends.** At $\gamma_0 = 0$ the equations reduce to $\Phi^{(l)}=\Phi^{(l-1)}$ and $G^{(l)}=G^{(l+1)}$, which is the static neural tangent kernel: the kernels of every layer are those of the initialization. For a two-layer network with whitened inputs the source solves the equations and finds that the norm of the error follows an ordinary differential equation that is linear decay at $\gamma_0=0$ and approaches a logistic curve as $\gamma_0$ grows (Section 4.1, Appendix F.1.1).
- **What is not assumed.** The source says these equations hold for any Gram matrix of the inputs and any labels, with no restriction on the structure of the data (Section 4.1).
- **The paper's symbols.** The source writes the pre-activation kernel as `H^\ell`, the two operators as `C^\ell` and `D^\ell`, and the response kernels as `A^\ell` and `B^\ell`; this note uses $\Phi^{(l)}$, $\mathcal{P}^{(l)}$ and $\mathcal{Q}^{(l)}$, and names the response kernels without a letter.
- **The matrix size.** On a grid of $T$ time points the kernels are matrices of size $nT \times nT$, and solving the equations costs time of order $n^3T^3$ (Section 7, Table 1).
