---
type: result
summary: "For a linear recurrent rate network of rank one, the ten inner products of its four weight vectors obey a closed system under gradient flow at every size; six of them do not enter the loss."
rigor: proved
kind: proposition
provenance: published
source: "[[ger2026learning]]"
locator: "Section 3, Eqs. (7)–(11); Appendix A.2, Eqs. (A.12)–(A.14)"
assumes: ["[[Rank-one linear recurrent rate network]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Neuron covariance of a two-layer linear network]]"]
quantity: ["[[Neuron covariance of a two-layer linear network]]"]
models: ["[[Linear recurrent networks]]"]
architectures: ["[[Recurrent networks]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Train the four weight vectors $a, u, v, r \in \mathbb{R}^m$ of a [[rank-one linear recurrent rate network]] by [[gradient flow (definition)|gradient flow]] on the [[squared loss]] of its output, integrated over an episode. The loss depends on the weights only through the four overlaps in

$$Z = \frac1m \begin{pmatrix} r^\top a & r^\top u \\ v^\top a & v^\top u \end{pmatrix} .$$

Let $Q$ be the $4 \times 4$ matrix of the inner products of $r, v, a, u$, in this order, and $D_Z$ the symmetric matrix with $\nabla_Z \mathcal{L}$ in its upper right and $\nabla_Z \mathcal{L}^\top$ in its lower left block. Then

$$\frac{\mathrm{d}Q}{\mathrm{d}t} = - \frac1m \bigl( D_Z \, Q + Q \, D_Z \bigr) ,$$

for every number of neurons $m$. The ten distinct entries of $Q$ therefore follow a closed system. Four of them are the overlaps in $Z$. The other six, $a^\top u$, $r^\top v$ and the four squared norms, do not enter the loss, and they set how fast the four move.

```quote
Together, $(\bm{\sigma},\tilde{\bm{\sigma}})$ provide a closed, 10-dimensional description of the learning dynamics in overlap space. In other words, initializations with the same ten overlaps yield identical input–output functions and learning trajectories, despite potentially differing along the high-dimensional parameter space.
```

> [!notation]
> - $Z$ — the $2 \times 2$ matrix of the four overlaps that the loss depends on.
> - $Q$ — the Gram matrix of the four weight vectors.
> - $D_Z$ — the symmetric $4 \times 4$ matrix with the gradient of the loss with respect to $Z$ in its off-diagonal blocks.

## Proof

Appendix A.2 of the source writes the ten equations out, and Appendix D the matrix form, there for rank two. The reason is the one for [[Gradient flow on two linear layers closes on the neuron covariance at every width|two linear layers]]. The source notes that the loss is a function of the product of the matrix with rows $r^\top, v^\top$ and the matrix with columns $a, u$ (Eq. (12)). So the network trains like a linear network with $L = 2$, width $m$, two inputs and two outputs, and $Q$ is its [[neuron covariance of a two-layer linear network|neuron covariance]].

## Remarks

- Two networks with the same four overlaps compute the same output for every input. If the other six differ, training can separate them: the source shows a pair of which one passes through a plateau and the other does not (Section 4.1, a simulation).
- The recurrent matrix is trained through its two factors. Training a full recurrent matrix from a start of rank one is a different flow.
- A network of rank two has 21 overlaps, and the number grows with the square of the rank (Appendix D).
- With the error function as activation the ten overlaps close in the limit $m \to \infty$ if the weights have a joint Gaussian law, and seven of them enter the loss. Training need not keep the law Gaussian, and the source reports that the prediction fails for a larger learning rate and for Adam (Section 5 and Appendix B.4.1).
