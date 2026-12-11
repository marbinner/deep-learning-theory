---
type: definition
kind: procedure
family: optimizer
summary: A stochastic preconditioned optimizer that keeps one matrix per dimension of each parameter tensor, of the second moment of the gradient contracted over the other dimensions, and scales each mode by the power -1/(2k) of its matrix.
axis: algorithm
source: "[[gupta2018shampoo]]"
locator: "Algorithm 1 and Algorithm 2"
order: first
momentum: none
decoupled-weight-decay: no
update-geometry: preconditioned
review: draft
---

**Shampoo** is a [[Stochastic gradient descent (definition)|stochastic]] preconditioned optimizer that keeps, for each parameter tensor, one preconditioning matrix per dimension of that tensor, and scales each mode of the tensor by the power $-1/(2k)$ of its matrix, $-1/4$ for a matrix. For a weight matrix $W \in \mathbb{R}^{m \times n}$ with stochastic gradient $G_t$ at step $t$, it starts from $\hat L_0 = \varepsilon I$ and $\hat P_0 = \varepsilon I$, and accumulates the second moment of the gradient from the left and from the right,

$$\hat L_t = \hat L_{t-1} + G_t G_t^\top, \qquad \hat P_t = \hat P_{t-1} + G_t^\top G_t,$$

and updates the parameters by

$$W_{t+1} = W_t - \eta \, \hat L_t^{-1/4} G_t \hat P_t^{-1/4},$$

where $\eta$ is the learning rate, $\varepsilon \geq 0$ is a small constant added to the two preconditioning matrices, and the powers $-1/4$ are taken of the symmetric positive semi-definite matrices, applying $x \mapsto x^{-1/4}$ to their eigenvalues. The update multiplies the gradient from the left and from the right, which is, after flattening, the step of full-matrix preconditioning with the $mn \times mn$ matrix $\hat L_t^{1/4} \otimes \hat P_t^{1/4}$, the Kronecker product of the two quarter powers; the flat gradient is never formed, so the auxiliary storage is $m^2 + n^2$ numbers instead of $m^2 n^2$. For a tensor of order $k$ with dimensions $n_1 \times \cdots \times n_k$, one matrix $\hat H^{(j)}_t$ of size $n_j \times n_j$ is kept for each dimension $j$, accumulated as $\hat H^{(j)}_t = \hat H^{(j)}_{t-1} + G_t^{(j)}$, the contraction of the gradient with itself along all dimensions but $j$, and the step multiplies each mode of the gradient by the power $-1/(2k)$ of its matrix,

$$W_{t+1} = W_t - \eta \, G_t \times_1 (\hat H^{(1)}_t)^{-1/2k} \times_2 \cdots \times_k (\hat H^{(k)}_t)^{-1/2k},$$

where $\times_j$ is the product of a tensor with a matrix on its $j$-th dimension, $\otimes$ is the Kronecker product, and $G_t^{(j)}$ is the contraction of the gradient tensor with itself along all dimensions but the $j$-th: $G_t^{(j)} = \operatorname{mat}_j(G_t)\operatorname{mat}_j(G_t)^\top$, with $\operatorname{mat}_j$ the matricization that stacks the slices of the tensor along dimension $j$ as rows.

> [!notation]
> - $G_t$ — the stochastic gradient of the loss with respect to the parameter tensor at step $t$.
> - $\hat L_t$ — the accumulated second moment of the gradient from the left: $\hat L_t = \varepsilon I + \sum_{s=1}^{t} G_s G_s^\top$.
> - $\hat P_t$ — the accumulated second moment of the gradient from the right: $\hat P_t = \varepsilon I + \sum_{s=1}^{t} G_s^\top G_s$.
> - $\hat H^{(j)}_t$ — the preconditioning matrix of dimension $j$ of a parameter tensor: $\hat H^{(j)}_t = \varepsilon I + \sum_{s=1}^{t} G_s^{(j)}$.
> - $\varepsilon$ — the constant added to each preconditioning matrix at initialization, $\hat L_0 = \varepsilon I$, $\hat P_0 = \varepsilon I$.
> - $s$ — an index over the steps whose gradients have been accumulated.
> - $T$ — the number of steps of the run.
> - $\operatorname{mat}_j$ — the matricization of a tensor: the matrix whose rows are the slices of the tensor along dimension $j$, vectorized.

```quote
Shampoo maintains a set of preconditioning matrices, each of which operates on a single dimension, contracting over the remaining dimensions. [...] Shampoo can be viewed as an efficient, practical and provable apparatus for approximately and implicitly using the full AdaGrad preconditioner, without falling back to diagonal matrices.
```

## Remarks

- The source writes the preconditioners as `L` and `R`, the gradient as `G`, and the parameter as `W`; this note keeps `G` and `W`, and writes the two preconditioners as $\hat L$ and $\hat P$ because $L$ is the depth and $R$ the risk in the wiki's notation. The source writes the learning rate as `\eta` already.
- The exponent $1/4$ comes from the analysis: it induces an overall step-size decay rate of $O(1/\sqrt{t})$, which is common in stochastic optimization methods (Section 1.1). The regret bound of Theorem 7 grows with the product of the traces of the quarter powers of the two accumulated second moments, each of which the paper scales as $O(T^{1/4})$ under mild conditions (Section 3), so that the bound over a run of $T$ steps is $O(\sqrt{T})$, the best possible in online or stochastic optimization.
- The source's experiments add two heuristic adjustments to the algorithm: a delayed update of the preconditioners, recomputing the matrix roots once every 20 to 100 steps, and momentum, the running average of the gradients $\overline G_t = 0.9\,\overline G_{t-1} + 0.1\,G_t$ (Section 6). This entry records the algorithm of Algorithms 1 and 2, without them.
- The source applies the update to each tensor of the model independently, which amounts to a block-diagonal preconditioner over the tensors: correlations between parameters in different tensors are ignored entirely (Section 5).
- For a dimension too large to store its preconditioner, the source activates a diagonal variant that keeps only the diagonal of each matrix, at the cost of a regret bound with the entrywise sup-norm of the comparator gap (Appendix A, Theorem 13).
