---
type: result
summary: In matrix completion and in a two-layer ReLU network, weight decay produces the grokking pattern, with test error falling only as the parameter norm falls.
rigor: empirical
provenance: published
source: "[[boursier2025theoretical]]"
locator: "Section 5 and Figures 2 and 3"
supports: ["[[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]"]
about: ["[[Grokking]]", "[[Origin of abrupt capability transitions]]"]
review: draft
---

Two regression experiments with weight decay show the grokking pattern that [[Gradient flow with small weight decay has two timescales]] explains, the second outside the theorem's hypotheses.

- **Low-rank matrix completion.** With a rank-three ground-truth matrix of size $20 \times 20$, 50% of the entries observed, factors $U, V \in \mathbb{R}^{20 \times 10}$ initialized with independent standard Gaussian entries, gradient descent with weight decay $10^{-3}$ and step size $10^{-2}$, the training loss falls to near zero early while the test loss stays high. Later the test loss falls to near zero while the squared Frobenius norms of $U$ and of $V$ fall. All but three singular values of $UV^\top$ decay to zero, and the remaining three approach the singular values of the ground truth.
- **Two-layer ReLU network.** With 100 hidden units of the form $\sum_j u_j \operatorname{ReLU}(v_j x + \gamma_j)$, a teacher that is a sum of three ReLUs, ten training points in $[-2, 2]$, squared loss, gradient descent with weight decay $10^{-3}$ for $10^6$ iterations, and initial weights of variance four, the training loss falls to near zero early while the test loss stays high. Later the test loss falls as the parameter norm falls, and the fitted function becomes smoother.

> [!notation]
> - $U$, $V$ — the two factors of the completed matrix, in $\mathbb{R}^{20 \times 10}$.
> - $u_j$ — the output weight of hidden unit $j$.
> - $v_j$ — the input weight of hidden unit $j$.
> - $\gamma_j$ — the bias of hidden unit $j$.
> - $\operatorname{ReLU}$ — the rectified linear activation.

## Method

The matrix-completion experiment minimizes the squared error on the observed entries of the product of the two factors, with gradient descent, the weight decay and step size stated above, and standard Gaussian initialization. The network experiment minimizes the mean squared error on the ten points with gradient descent, the weight decay and number of iterations stated above; the student has 100 hidden units and the initial weights are independent Gaussians of variance four. Both are simulations written for the paper, not proofs of the theorem.

## Remarks

- On [[Origin of abrupt capability transitions]]: in the two regression settings of the simulations — low-rank matrix completion and a two-layer ReLU network on ten points — the test loss falls only while the parameter norm falls under weight decay, and the source's theory puts both the plateau and the drop at order $1/\lambda$ in training time, so the apparent abruptness of the grokking drop is a feature of the logarithmic time scale on which it is plotted and of the size of the weight decay, not a change in the model at one instant: the simulations are empirical instances of this account in settings where the theorem's hypotheses do not all hold.
- These are simulations of the mechanism, not tests of its statistical consequence. The paper says that smaller and larger initializations change the size of the second phase, and that the theorem itself assumes bounded trajectories, so a ReLU network, which is not smooth, is outside its hypotheses.
