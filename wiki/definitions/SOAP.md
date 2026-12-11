---
type: definition
kind: procedure
family: optimizer
summary: An optimizer that runs AdamW on the gradient rotated into the eigenbasis of Shampoo's Kronecker-factored preconditioner, which is refreshed every few steps.
axis: algorithm
source: "[[vyas2024soap]]"
locator: "Section 4.1 and Algorithm 3"
variant-of: "[[Shampoo]]"
built-from: "[[AdamW]]"
order: first
adaptive: yes
momentum: moving-average
decoupled-weight-decay: yes
state-per-parameter: 2
update-geometry: preconditioned
review: draft
---

**SOAP** (Shampoo with Adam in the Preconditioner's eigenbasis) is an optimizer that keeps the two Kronecker factors of the gradient covariance that [[Shampoo]] maintains, rotates the gradient into their eigenbasis, and runs [[AdamW]] there, refreshing the eigenvectors every $\kappa$ steps. For a layer with weight matrix $W \in \mathbb{R}^{m_l \times m_{l-1}}$ and gradient $G_t$ at step $t$, it keeps the two factors and the two running averages

$$P_t = \beta_2 P_{t-1} + (1-\beta_2) G_t G_t^\top, \qquad C_t = \beta_2 C_{t-1} + (1-\beta_2) G_t^\top G_t,$$

$$M_t = \beta_1 M_{t-1} + (1-\beta_1) G_t, \qquad V_t = \beta_2 V_{t-1} + (1-\beta_2)\, \tilde G_t \odot \tilde G_t,$$

where $\tilde G_t = U_t^\top G_t Z_t$ is the gradient rotated by the eigenvector matrices $U_t$ and $Z_t$ of the two factors, and $\odot$ is the entrywise product. The eigenvectors are refreshed from $P_t$ and $C_t$ only every $\kappa$ steps; between two refreshes $U_t$ and $Z_t$ are held fixed, while $V_t$ keeps adapting in the rotated coordinates at every step. The step is

$$W_t = W_{t-1} - \eta \, U_t \, \frac{U_t^\top M_t Z_t}{\sqrt{V_t} + \xi} \, Z_t^\top,$$

with the square root and the division entrywise, and with the bias correction and the decoupled weight decay of [[AdamW]] applied as in that optimizer.

> [!notation]
> - $G_t$ — the gradient of the loss on the batch at step $t$ with respect to the layer's weight matrix.
> - $P_t$ — the running average of $G_t G_t^\top$, one of Shampoo's two Kronecker factors.
> - $C_t$ — the running average of $G_t^\top G_t$, the other Kronecker factor.
> - $U_t$ — the orthogonal matrix whose columns are the eigenvectors of $P$ from the last refresh, held fixed until the next one.
> - $Z_t$ — the orthogonal matrix whose columns are the eigenvectors of $C$ from the last refresh, held fixed until the next one.
> - $M_t$ — the running average of the gradient, in the original coordinates.
> - $V_t$ — the running average of the entrywise square of the rotated gradient.
> - $\tilde G_t$ — the gradient rotated into the eigenbasis, $U_t^\top G_t Z_t$.
> - $\kappa$ — the preconditioning frequency: the number of steps between two updates of the eigenvectors. The source writes `f`.

```quote
Explicitly, we study SOAP (ShampoO with Adam in the Preconditioner’s eigenbasis) an algorithm that runs AdamW in the eigenbasis provided by Shampoo.
```

## Remarks

- The source writes the weight matrix of a layer as `W`, its gradient as `G`, the two factors as `L` and `R`, their eigenvector matrices as `Q_L` and `Q_R`, and the two running averages as `M` and `V`. The wiki writes $L$ for the depth and $R$ for the risk, so this note writes the factors as $P_t$ and $C_t$ and the eigenvector matrices as $U_t$ and $Z_t$.
- The source's Algorithm 3 omits bias correction and weight decay for brevity and says that the implementation uses both as [[AdamW]] does (Section 4.1). The update above leaves them out in the same way.
- For one-dimensional parameters the source runs AdamW itself, and for a layer with a dimension so large that keeping the eigenvector matrix would be too expensive it fixes the corresponding rotation to the identity; with both rotations at the identity the algorithm reduces to Adam (Section 4.1).
- The source proves that idealized Shampoo with power $1/2$ is Adafactor run in the eigenbasis of its preconditioner (Claim 1), and builds SOAP by replacing Adafactor with AdamW; it reports that using AdamW instead of Adafactor gives very small improvements (Section 7.2 and Figure 6). It gives no convergence guarantee for SOAP.
