---
type: result
summary: "When width and input dimension grow together, online SGD on a teacher of the same width first learns its linear part in about d steps and its quadratic part in about d squared steps, and two overlap statistics fix the loss until then."
rigor: heuristic
provenance: published
source: "[[zhou2026mesoscopic]]"
locator: "Sections III.1 and III.2, Eqs. (8), (10) and (11); Appendices A to D"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher network as wide as the student with Gaussian weights]]", "[[Two-layer network with fixed readouts of one over the square root of the width]]", "[[One-pass SGD with the norm of the whole weight matrix held fixed]]", "[[Width proportional to the input dimension in online learning at a vanishing learning rate]]", "[[Overlaps between neurons stay jointly Gaussian and their averages concentrate]]", "[[Squared loss]]"]
shows: ["[[Simplicity-to-complexity learning order]]"]
quantity: ["[[Population risk]]"]
models: ["[[Two-layer network]]", "[[Teacher-student setup]]", "[[Committee machine]]"]
about: ["[[Learning order from the data distribution]]", "[[Feature discovery under competition]]"]
review: draft
---

A two-layer network of width $m$ learns a teacher of the same width by online SGD on the squared loss, in the limit $m, d \to \infty$ at a fixed ratio $m/d$. For two weight matrices $U, V$ with rows $u_i, v_j$ let

$$Q_k(U, V) = \frac{1}{m} \sum_{i,j=1}^m \left(\frac{\langle u_i, v_j \rangle}{d}\right)^k .$$

The population risk depends on the weights only through these averages:

$$R = \sum_{k \ge 1} \frac{\mu_k^2}{k!} \bigl( Q_k(W^\star, W^\star) - 2 Q_k(W^\star, W) + Q_k(W, W) \bigr).$$

Here $W^\star$ is the first-layer matrix of the teacher and $W$ that of the student, with the value $W_t$ after $t$ steps. Under the assumption that the overlaps stay jointly Gaussian and concentrate, training has two phases before single neurons align with single teacher neurons.

1. **The linear part, in $t \asymp d/\eta$ steps.** The averages with $k = 1$ follow a closed linear recursion:

$$Q_1(W^\star, W_{t+1}) - Q_1(W^\star, W_t) = \frac{2 \eta \mu_1^2}{d} \bigl( Q_1(W^\star, W^\star) - Q_1(W^\star, W_t) \bigr),$$

$$Q_1(W_{t+1}, W_{t+1}) - Q_1(W_t, W_t) = \frac{4 \eta \mu_1^2}{d} \bigl( Q_1(W^\star, W_t) - Q_1(W_t, W_t) \bigr).$$

2. **The quadratic part, in $t \asymp d^2/\eta$ steps.** The averages with $k = 2$ follow a closed recursion of their own, with steps of size $\eta \mu_2^2/d^2$.

The averages with $k \ge 3$ keep their initial values: one within the teacher and within the student, and zero between the two. The risk then stops at the plateau

$$2 \sum_{k \ge 3} \frac{\mu_k^2}{k!},$$

where the student computes the quadratic approximation of the teacher. For an activation with $\mu_k = 0$ for all $k \ge 3$ the plateau is zero, and the description covers all of training.

```quote
Our main finding is that the dynamics close on two order parameters before specialization, but not after. In the early stages of learning, the student only learns the first two Hermite modes of the teacher function, and its dynamics reduce to an autonomous low-dimensional system of ODEs under a “Gaussian closure” assumption on the correlations between teacher and student neurons.
```

> [!notation]
> - $U$ — any $m \times d$ weight matrix, with rows $u_1, \dots, u_m$.
> - $V$ — a second one, with rows $v_1, \dots, v_m$.
> - $v_j$ — the $j$-th row of $V$.
> - $u_i$ — the $i$-th row of $U$.
> - $Q_k(U, V)$ — the average over the neurons of $U$, summed over those of $V$, of the $k$-th power of the overlap of their weight vectors.
> - $W^\star$ — the first-layer weight matrix of the teacher.

## Derivation

In the source. The Hermite expansion of the activation turns the equations of Saad and Solla for the overlaps into a list of equations for the averages $Q_k$. The list is coupled, because the gradient contains products of overlap matrices. The equations for $k = 1$ close by themselves to leading order. The equation for $k = 2$ closes only if the joint distribution of the overlaps is Gaussian, so that every product of overlaps is a function of the first two moments. That step, and the concentration of the averages, are assumed and not proved.

## Remarks

- **Collective learning.** At the plateau the student has learned $\sum_j w_j$ and $W^\top W$ of the teacher, which fixes its weights only up to a rotation that mixes the neurons. No student neuron is close to a teacher neuron yet.
- In simulations with $m = 400$ and $d = 100$ the predicted loss follows the measured one up to the end of the plateau, for ReLU, ELU and tanh (Fig. 4).
- For an odd activation such as tanh, $\mu_2 = 0$ and the second phase is absent.
- The paper does not derive a power law of the loss, and all teacher neurons have the same weight.
- [[The specialization time of a network as wide as its input grows as a power set by the first higher Hermite coefficient]] says when the description breaks down.
