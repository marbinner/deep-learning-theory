---
type: definition
kind: object
summary: A recurrent network whose state update is linear in the state and the input, so the whole sequence is one convolution with the powers of the recurrent matrix, computable in parallel as a scan.
axis: architecture
source: "[[orvieto2023resurrecting]]"
locator: "Section 2.1, Eq. (1) with the identity activation"
review: draft
---

A **linear recurrent network** is a [[Recurrent network (definition)|recurrent network]] whose activation is the identity, so that the hidden state $h_\tau \in \mathbb{C}^m$ at step $\tau = 1, \dots, T$ obeys

$$h_\tau = A h_{\tau-1} + U x_\tau, \qquad v_\tau = C h_\tau + D x_\tau,$$

with the same matrices at every step: $A \in \mathbb{C}^{m \times m}$ the recurrent matrix, $U \in \mathbb{C}^{m \times d}$ the input matrix, $C \in \mathbb{C}^{o \times m}$ the output matrix, $D \in \mathbb{C}^{o \times d}$ a skip term, and $h_0 = 0$. The source allows the skip term $D \ne 0$ and calls the layer linear exactly when the activation of the [[Recurrent network (definition)|definition]] is the identity; the entries may be complex, and the real part is kept at the output. Unrolled from $h_0 = 0$,

$$h_\tau = \sum_{j=0}^{\tau-1} A^{j} U x_{\tau-j},$$

so the state at every step is a weighted sum of the inputs with the weights the powers of $A$: the map from the input sequence to the state sequence is a causal linear map, and with the output map it is a convolution with the kernel $\kappa_j = C A^{j} U$. The source parameterizes the models of this page by the eigenvalues of $A$: a diagonal $A = \operatorname{diag}(\zeta_1, \dots, \zeta_m)$ makes the $m$ coordinates of the state evolve independently, each a scalar recurrence $h_{\tau,i} = \zeta_i h_{\tau-1,i} + (U x_\tau)_i$ whose kernel is the geometric sequence $(\zeta_i^j)_{j \ge 0}$.

> [!notation]
> - $\mathbb{C}$ — the field of complex numbers.
> - $v_\tau$ — the output of the layer at step $\tau$, a vector in $\mathbb{C}^o$; the source writes `y_k`.
> - $C$ — the output matrix, in $\mathbb{C}^{o \times m}$; the source writes `C`.
> - $D$ — the skip term from the input to the output; the source writes `D`.
> - $\zeta_j$ — the $j$-th eigenvalue of a diagonal recurrent matrix; the source writes it $\lambda$ and gathers them in `Λ`.
> - $\kappa_j$ — the convolution kernel of the layer at lag $j$: $\kappa_j = C A^{j} U$; the source writes `K`.

```quote
$\displaystyle x_{k}=\sigma(Ax_{k-1}+Bu_{k}),\quad y_{k}=Cx_{k}+Du_{k},$ [...] starting from $x_{0}=0\in\mathbb{R}^{N}$. $\sigma$ here denotes a nonlinearity, often chosen to be a $\tanh$ or sigmoid activation. If $\sigma$ is the identity function, then we say the RNN layer is linear. [...] $x_{k}=\sum_{j=0}^{k-1}A^{j}Bu_{k-j}.$$
```

## Remarks

- The source writes the recurrence with the activation applied after the sum, as the [[Recurrent network (definition)|definition]] does, and defines the linear RNN layer as the case in which the activation $\sigma$ of Eq. (1) is the identity function (Section 2.1). It writes the state `x`, the input `u`, the output `y`, the input matrix `B`, the output matrix `C`, the skip `D`, the state size `N` and the sequence position `k`; this note writes them $h_\tau$, $x_\tau$, $v_\tau$, $U$, $C$, $D$, `m` and $\tau$, because $x$ is the input, $y$ the label, `N` the number of examples and `L` the depth in this wiki, and it keeps the step $\tau$ and the state $h_\tau$ of the [[Recurrent network (definition)|definition]], complexifying the state space where the source does.
- The source works over the complex numbers for the diagonal form and keeps the real part of the output (Section 3.2); the dense form of Eq. (1) is real. The source works over the complex numbers because a non-symmetric real matrix needs complex entries to be diagonal: for $A=((0,1)(-1,0))$ the eigenvalues are $\pm\mathrm{i}$ and there is no real diagonal basis (Section 3.2.1, footnote 5). Section E.3 gives the real alternative, in which each conjugate pair of eigenvalues becomes a $2\times 2$ real block rather than a real diagonal.
- The unrolled form $h_\tau = \sum_{j=0}^{\tau-1} A^{j} U x_{\tau-j}$ is Eq. (4) of the source; the statement that the layer is a convolution with the kernel $(C A^{j} U)_{j}$ is the same computation read as a filter, as the state-space papers write it: [[gupta2022diagonal]], Section 2, Eqs. (3) to (5).
- Because the update is linear, the recurrence is an associative scan: the state at step $\tau$ is computed from the state at any earlier step by the same matrix power, so all steps are computed in parallel instead of one after another (Section 2.1, "Some key differences"; [[gupta2022diagonal]], Section 2). The nonlinearity of the activation is what forces the sequential computation in a [[Recurrent network (definition)|recurrent network]].
- A linear recurrent network is a linear map of the whole sequence: it cannot compute a map that is not shift-invariant and linear in the input, and the source's appendix makes this precise in the frequency domain — a linear RNN scales and shifts the frequencies present in the input and cannot create new ones (Section E.1.1). The source's expressivity argument shows that interleaving the linear recurrence with nonlinear position-wise blocks is enough to approximate nonlinear transition maps: a ReLU convolves the Fourier transform of the signal with a kernel that moves information to higher frequencies (Section E.1, Proposition 4).
- The gated recurrences of modern sequence models — the [[Griffin recurrence]], the selection of [[Mamba]] — keep the linear dependence on the state but let the coefficients depend on the input at each step; those are not linear recurrent networks under this definition, and the state-space literature calls the fixed-coefficient case non-gated ([[state space model layer]]). Neither of the two sources of this page names Griffin or Mamba; the classification is this wiki's reading of the definition.