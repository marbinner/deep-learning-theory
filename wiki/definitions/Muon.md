---
type: definition
kind: procedure
family: optimizer
order: first
adaptive: no
momentum: heavy-ball
decoupled-weight-decay: yes
state-per-parameter: 1
update-geometry: orthogonalized
summary: "An optimizer for the weight matrices of hidden layers that orthogonalizes the momentum of the gradient by a Newton-Schulz iteration before stepping."
axis: algorithm
source: "[[liu2025muon]]"
locator: "Equations (1) and (3)"
review: draft
---

**Muon** (momentum orthogonalized by Newton-Schulz) is an optimizer for the two-dimensional weight matrices of a network's hidden layers. It forms the momentum of the gradient as [[Stochastic gradient descent with momentum]] does, replaces the momentum matrix by the product of the two orthogonal factors of its singular value decomposition, and steps along the result. With $G_t = \nabla_W \mathcal{L}_t(W_{t-1})$ the gradient of the loss at step $t$, $W_t$ the weight matrix, $\eta$ the learning rate, $\rho$ the momentum coefficient and $\lambda$ the weight decay coefficient, it iterates

$$u_t = \rho \, u_{t-1} + G_t, \qquad W_t = W_{t-1} - \eta \, (\operatorname{Ortho}(u_t) + \lambda \, W_{t-1}),$$

where $u_0 = 0$ and $\operatorname{Ortho}(u) = UV^\top$ for the singular value decomposition $u = U\Lambda V^\top$: a matrix with orthonormal rows or columns. The decay is the paper's Equation (3); its Equation (1) is the same update with $\lambda = 0$, and a footnote records that the original implementation omits weight decay. The orthogonalization is computed by a Newton-Schulz iteration, which approximately solves it: from $E_0 = u_t / \lVert u_t \rVert_{\mathrm{F}}$, five steps of

$$E_k = a_0 \, E_{k-1} + a_1 \, (E_{k-1} E_{k-1}^\top) E_{k-1} + a_2 \, (E_{k-1} E_{k-1}^\top)^2 E_{k-1}$$

with $(a_0, a_1, a_2) = (3.4445, -4.7750, 2.0315)$ give $E_5 \approx \operatorname{Ortho}(u_t)$, and the paper writes $\operatorname{Ortho}(u_t)$ for $E_5$ in the update.

> [!notation]
> - $G_t$ — the gradient of the loss with respect to the weight matrix at step $t$.
> - $\operatorname{Ortho}$ — the map that takes a matrix to the product $UV^\top$ of the orthogonal factors of its singular value decomposition.
> - $U$, $\Lambda$, $V$ — the factors of the singular value decomposition $u = U\Lambda V^\top$, with $\Lambda$ diagonal.
> - $E_k$ — the iterate of the Newton-Schulz iteration after $k$ steps.
> - $a_0$, $a_1$, $a_2$ — the coefficients of the Newton-Schulz iteration.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
Muon (Jordan et al., 2024) has recently been proposed to optimize neural network weights representable as matrices. At iteration $t$, given current weight $\mathbf{W}_{t-1}$, momentum $\mu$, learning rate $\eta_{t}$ and objective $\mathcal{L}_{t}$, the update rule of the Muon optimizer can be stated as follows: [...] Here, $\mathbf{M}_{t}$ is the momentum of gradient at iteration $t$, set as a zero matrix when $t=0$. In Equation 1, a Newton-Schulz iteration process (Bernstein & Newhouse, 2024) is adopted to approximately solve $(\mathbf{M}_{t}\mathbf{M}^{\mathrm{T}}_{t})^{-1/2}\mathbf{M}_{t}$. Let $\mathbf{U}\mathbf{\Sigma}\mathbf{V}^{\mathrm{T}}=\mathbf{M}_{t}$ be the singular value decomposition (SVD) of $\mathbf{M}_{t}$, we will have $(\mathbf{M}_{t}\mathbf{M}^{\mathrm{T}}_{t})^{-1/2}\mathbf{M}_{t}=\mathbf{U}\mathbf{V^{T}}$, which orthogonalizes $\mathbf{M}_{t}$.
```

## Remarks

- The source writes the velocity as `\mathbf{M}_t`, the learning rate as `\eta_t`, the orthogonalized update as `\mathbf{O}_t` and the momentum coefficient as `\mu`, and the Newton-Schulz iterate as `\mathbf{X}_k` with coefficients `a`, `b` and `c`; this note uses the symbols of [[Stochastic gradient descent with momentum]] for the velocity and the momentum coefficient, writes the coefficients as $a_0$, $a_1$ and $a_2$, and translates the rest.
- The paper's Equation (1) has no weight decay, and its footnote says that the original implementation omits it; the paper adds the decoupled decay of Equation (3), applied to the parameters outside the orthogonalized step, and reports that the weights of vanilla Muon grew too large over a long run, while Muon with weight decay outperformed both vanilla Muon and AdamW in the over-trained regime.
- The source scales each matrix's update by the square root of its larger dimension to cancel the dependence of the update root mean square on the shape (Lemma 1), and multiplies the update by 0.2 to match the update root mean square of AdamW.
- The source gives the update root mean square of a full-rank matrix parameter as the inverse square root of its larger dimension (Lemma 1), and uses a momentum of 0.95 and five Newton-Schulz steps.
- Muon applies only to matrix parameters. The source uses [[AdamW]] for the non-matrix parameters, such as the normalization weights, the embedding and the prediction head, and keeps one momentum buffer of the size of each weight matrix, half of what AdamW keeps.
- The equal singular values of the step can be replaced by inverted or pseudo-random ones at little cost in one test on GPT-2: [[Random or inverted singular values in place of Muon's equal ones give nearly the same validation loss on GPT-2]].
- Muon has an [[implicit bias]] of its own on homogeneous networks. It is proved for exact orthogonalization, infinitesimal steps and a vanishing learning rate, if the run converges in direction: [[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]].
- The paper attributes the optimizer to Jordan et al. (2024) and reports a scaling law in which it is about twice as compute-efficient as AdamW, together with the 3B/16B mixture-of-experts model Moonlight trained with it.
