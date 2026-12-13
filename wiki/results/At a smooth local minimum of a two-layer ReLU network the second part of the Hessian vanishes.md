---
type: result
summary: "For a network with one hidden layer of ReLU units, the second part of the Hessian has eigenvalues ± the norm of one vector per unit and zeros, and it vanishes at every local minimum where the network is twice differentiable."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
assumes: ["[[Two-layer ReLU network with a bias and an unnormalized readout]]", "[[Loss continuously differentiable in the prediction]]"]
independent-of: ["data", "target", "initialization", "algorithm", "regime"]
contradicts: ["[[The second Hessian part has a finite fraction of negative directions]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Jamming transition in neural networks]]", "[[Hessian spectrum]]"]
review: draft
---

Take a [[Two-layer ReLU network with a bias and an unnormalized readout|network with one hidden layer of ReLU units]], $f(x;\theta) = \sum_{j=1}^m V_j \varphi(w_j^\top x + b_j)$ with $x \in \mathbb{R}^d$, so that it has $p = m(d+2)$ parameters. Train it on $n$ examples $(x_i, y_i)$ by the objective $\mathcal{L}(\theta) = \frac{1}{n}\sum_{i=1}^n \ell(f(x_i;\theta), y_i)$, with a loss [[Loss continuously differentiable in the prediction|continuously differentiable in the prediction]]. Write $c_i = \frac{1}{n}\,\partial_f \ell(f(x_i;\theta), y_i)$, and write the second part of the Hessian, the part that carries the curvature of the network rather than that of the loss, as

$$H_{\mathrm{p}} = \sum_{i=1}^n c_i \, \nabla_\theta^2 f(x_i;\theta).$$

At a parameter $\theta$ at which no pre-activation $w_j^\top x_i + b_j$ of a training input is zero, the network is twice differentiable. Let

$$g_j = \sum_{i=1}^n c_i \, \varphi'(w_j^\top x_i + b_j) \begin{pmatrix} x_i \\ 1 \end{pmatrix} \in \mathbb{R}^{d+1}$$

for each unit $j$, and let $q$ be the number of units with $g_j \neq 0$. At such a parameter:

1. **The spectrum.** The eigenvalues of $H_{\mathrm{p}}$ are $\lVert g_j \rVert$ and $-\lVert g_j \rVert$ for each unit with $g_j \neq 0$, and $0$ with multiplicity $p - 2q$. The spectrum is symmetric about zero, for every dataset and every labelling. The number $p_-$ of negative eigenvalues is $q \le m$, so their fraction is $C_0 = p_-/p \le 1/(d+2)$.
2. **At a critical point.** If $\theta$ is a critical point of $\mathcal{L}$, then $g_j = 0$ for every unit whose second-layer weight $V_j$ is not zero.
3. **At a local minimum.** If $\theta$ is a local minimum of $\mathcal{L}$, then $g_j = 0$ for every unit, and so $H_{\mathrm{p}} = 0$: it has no negative eigenvalue at all.

> [!notation]
> - $c_i$ — the weight of example $i$ in the second part of the Hessian, $\frac{1}{n}$ times the derivative of its loss in the prediction.
> - $H_{\mathrm{p}}$ — the second part of the Hessian of the objective, the sum over the examples of $c_i$ times the Hessian of the network's output in the parameters.
> - $g_j$ — the vector of unit $j$ that sets the two non-zero eigenvalues of its block of $H_{\mathrm{p}}$.
> - $q$ — the number of units $j$ with $g_j \neq 0$.
> - $p_-$ — the number of negative eigenvalues of $H_{\mathrm{p}}$.
> - $C_0$ — the fraction $p_-/p$ of negative eigenvalues of $H_{\mathrm{p}}$.
> - $u$ — a direction in the parameters of one unit, used in the proof.
> - $s$ — a small change of one second-layer weight, used in the proof.
> - $r$ — a small step along a direction, used in the proof.

## Proof

**The block structure.** No pre-activation of a training input is zero at $\theta$, so each keeps its sign on a neighbourhood of $\theta$. There each $\varphi'(w_j^\top x_i + b_j)$ is a constant in $\{0, 1\}$, and

$$f(x_i;\theta) = \sum_{j=1}^m V_j \, \varphi'(w_j^\top x_i + b_j)\,(w_j^\top x_i + b_j).$$

Each term is linear in $V_j$ and linear in $(w_j, b_j)$, and no term involves two units. So the only second derivatives that are not zero are those between $V_j$ and $(w_j, b_j)$ of the same unit, and these equal $\varphi'(w_j^\top x_i + b_j)\,(x_i, 1)$. Order the parameters unit by unit, $V_j$ first. Then $H_{\mathrm{p}}$ is block diagonal with $m$ blocks of size $d+2$:

$$\begin{pmatrix} 0 & g_j^\top \\ g_j & 0 \end{pmatrix}.$$

**Item 1.** Fix a block with $g_j \neq 0$. The vectors $(1, g_j/\lVert g_j\rVert)$ and $(-1, g_j/\lVert g_j\rVert)$ are eigenvectors with eigenvalues $\lVert g_j \rVert$ and $-\lVert g_j \rVert$. The $d$ vectors $(0, u)$ with $u$ orthogonal to $g_j$ are eigenvectors with eigenvalue $0$. A block with $g_j = 0$ is zero. So each unit with $g_j \neq 0$ contributes one negative eigenvalue, one positive eigenvalue and $d$ zeros, and the others contribute $d+2$ zeros. Hence $p_- = q \le m$ and $C_0 \le m/(m(d+2)) = 1/(d+2)$.

**Item 2.** The gradient of the objective in the first-layer parameters of unit $j$ is

$$\nabla_{(w_j, b_j)} \mathcal{L} = \sum_{i=1}^n c_i \, V_j \, \varphi'(w_j^\top x_i + b_j) \begin{pmatrix} x_i \\ 1 \end{pmatrix} = V_j \, g_j.$$

It is zero at a critical point. So $g_j = 0$ whenever $V_j \neq 0$.

**Item 3.** The objective is differentiable at $\theta$, so a local minimum is a critical point, and by item 2 only units with $V_j = 0$ remain. Suppose such a unit has $g_j \neq 0$. Change only this unit: set its second-layer weight to $s$ and its first-layer parameters to $(w_j, b_j) - r g_j$. Take $r > 0$ small enough that no pre-activation of unit $j$ on a training input changes sign. The output on $x_i$ then changes by

$$s \, \varphi'(w_j^\top x_i + b_j)\,\bigl(w_j^\top x_i + b_j - r\, g_j^\top (x_i, 1)\bigr) = s\,\varphi(w_j^\top x_i + b_j) - s\, r\, \varphi'(w_j^\top x_i + b_j)\, g_j^\top (x_i, 1).$$

The loss is continuously differentiable in the prediction. So, with $r$ fixed and $s \to 0$, the objective changes by

$$s \sum_{i=1}^n c_i \, \varphi(w_j^\top x_i + b_j) - s\, r\, \lVert g_j \rVert^2 + o(s).$$

The first sum is $\partial \mathcal{L}/\partial V_j$, which is zero at a critical point. The change is therefore $-s\, r\, \lVert g_j\rVert^2 + o(s) < 0$ for small $s > 0$, and $\theta$ is not a local minimum. Hence $g_j = 0$ for every unit, and $H_{\mathrm{p}} = 0$ by the block structure.

## Remarks

- **The source's case.** [[spigler2020jamming]] uses the quadratic hinge loss with margin one, and defines the second part as the sum over the unsatisfied examples of the gap times the Hessian of the gap. This is $H_{\mathrm{p}}$ with $c_i = -y_i \max(0, 1 - y_i f(x_i;\theta))/n$. When the loss is twice differentiable in the prediction, the Hessian of $\mathcal{L}$ is $H_{\mathrm{p}}$ plus a positive semi-definite part, the sum of the second derivatives of the loss times the outer products of the gradients of the output.
- **What it says about the conjecture.** [[The second Hessian part has a finite fraction of negative directions]] says that at a minimum the fraction of negative eigenvalues of $H_{\mathrm{p}}$ stays finite as the sizes grow at a fixed ratio of examples to parameters, for generic architectures and datasets. For a network with one hidden layer of ReLU units:
  - item 3 makes the fraction zero at every local minimum where the Hessian exists, for every dataset and every size;
  - item 1 bounds it by $1/(d+2)$ at every point where the Hessian exists, and this bound goes to zero when the input dimension grows with the size;
  - the value $C_0 = 1/2$ that the source reports for ReLU does not hold for this architecture at any input dimension $d \ge 1$.

  The source's stability argument rests on the count $p_-$ at a minimum. At such a minimum it gives no constraint: there $p_- = 0$ whatever the number of parameters.
- **What it leaves open.** The source itself notes that a minimum of a ReLU network can sit on a cusp, where some pre-activations are zero and the Hessian is not defined. It then counts the directions that a cusp stabilizes. This result says nothing about such minima, and nothing about networks with more than one hidden layer. For those, [[The second Hessian part of a ReLU network vanishes on the parameters of each layer]] gives only an upper bound on the fraction.
- **Variants.** A factor in front of the sum, such as $1/\sqrt{m}$, rescales the $V_j$ and changes none of the three items. A bias on the output adds one parameter on which $H_{\mathrm{p}}$ is zero. Without the hidden biases, the blocks have size $d+1$, and the bound of item 1 becomes $1/(d+1)$.
- Items 2 and 3 use only that the network is linear in each $V_j$ and linear in $(w_j, b_j)$ near $\theta$, and that the second derivatives between them are the first derivatives divided by $V_j$. The same holds for any activation that is linear on each piece, such as the leaky ReLU, with $\varphi'$ its slope on each piece.
