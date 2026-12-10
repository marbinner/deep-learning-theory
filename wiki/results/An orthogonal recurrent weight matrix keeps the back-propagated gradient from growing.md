---
type: result
summary: An orthogonal recurrent weight matrix bounds the transported part of the back-propagated gradient by the product of the activation derivatives, so it does not grow if they are at most one and vanishes if they are below one.
rigor: proved
kind: proposition
provenance: published
source: "[[arjovsky2016unitary]]"
locator: "Section 2, Eqs. (2) to (4)"
assumes: ["[[Recurrent network (definition)]]", "[[Bounded derivative of the activation]]"]
independent-of: [data, target, objective, initialization, algorithm, regime]
architectures: ["[[Recurrent networks]]"]
about: ["[[Vanishing and exploding gradients]]"]
review: draft
---

Let the recurrent weight matrix of a [[recurrent network (definition)|recurrent network]] be orthogonal, $A^\top A = I$, and let the derivative of its activation be bounded by $\gamma$ in absolute value. For any differentiable objective $\mathcal{L}$ and any two steps $k < T$, the part of the gradient of the objective with respect to the state at step $k$ that is transported from step $T$ is at most $\gamma^{T-k}$ times the gradient with respect to the state at step $T$,

$$\left\lVert \frac{\partial \mathcal{L}}{\partial h_T} \frac{\partial h_T}{\partial h_k} \right\rVert \le \gamma^{T-k} \left\lVert \frac{\partial \mathcal{L}}{\partial h_T} \right\rVert .$$

In particular, if $\gamma \le 1$ the norm does not grow as the number of steps between $k$ and $T$ grows, and if $\gamma < 1$ it decays exponentially in that number.

```quote
If the weight matrices $\mathbf{W}_{k}$ are norm preserving (i.e. orthogonal), then we prove [...] Since $\mathbf{D}_{k}$ is diagonal, $\left\lVert\mathbf{D}_{k}\right\rVert=\max_{j=1,...,n}|\sigma^{\prime}(z_{k}^{(j)})|$, with $z_{k}^{(j)}$ the $j$-th pre-activation of the $k$-th hidden layer. [...] With ReLU nonlinearities, we thus have

$$\left\lVert\frac{\partial C}{\partial h_{t}}\right\rVert\leq\left\lVert\frac{\partial C}{\partial h_{T}}\right\rVert\prod_{k=t}^{T-1}\left\lVert\mathbf{D}_{k+1}\right\rVert=\left\lVert\frac{\partial C}{\partial h_{T}}\right\rVert.$$

Most notably, this result holds for a network of arbitrary depth and renders engineering tricks like gradient clipping unnecessary.
```

## Proof

In the source, Section 2. By the chain rule the part of the gradient at an earlier state that is transported from the last state is the gradient with respect to the last state times the product of the Jacobians of the steps between them. Each Jacobian is a diagonal matrix of activation derivatives times an orthogonal matrix, and an orthogonal matrix has operator norm one, so each factor has norm at most the largest absolute derivative. The product of the factors is therefore at most $\gamma^{T-k}$ (Eqs. (2) to (4) of the source).

## Remarks

- The source writes the objective as `C` and the diagonal matrix of activation derivatives as `D_k`; this note writes the objective as $\mathcal{L}$ and the state as $h_k$, as the [[Notation]] does.
- The bound is on the part of the gradient with respect to a hidden state that is transported through the recurrence. The gradient with respect to a parameter also contains the derivative of the state at the step where the parameter enters, and an objective that reads the state at every step contributes a direct term at every step; the source bounds neither, and the statement is about the transported part.
- The source's matrices are allowed to differ from step to step; the recurrent network of the [[Recurrent network (definition)|definition]] uses one matrix $A$ at every step, which is the case in which all of them are the same orthogonal matrix.
- The bound is a sufficient condition for the gradient not to explode, not a statement that training finds orthogonal weights. The source constructs a parameterization that keeps the matrix unitary throughout training (Sections 3 and 4) and reports experiments on long-dependency tasks (Section 5).
