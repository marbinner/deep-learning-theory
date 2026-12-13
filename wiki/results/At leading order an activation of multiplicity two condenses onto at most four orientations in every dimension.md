---
type: result
summary: "At leading order in a small initialization, the input weights of a two-layer network whose activation has multiplicity two condense onto at most four orientations, whatever the input dimension: the conjectured bound holds for it."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
assumes: ["[[Small initialization of the weights]]", "[[Valid leading-order Taylor expansion of the activation]]", "[[Gradient flow (definition)]]", "[[Squared loss]]"]
independent-of: ["data", "target", "regime"]
supports: ["[[Maximal number of condensed orientations is twice the multiplicity of the activation]]"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Multiplicity of an activation function]]", "[[Condensation of hidden weights]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Take a [[Two-layer network (definition)|network with one hidden layer]] of $m$ units, $f(x) = \sum_{j=1}^m a_j \varphi(w_j \cdot x)$ with $x \in \mathbb{R}^d$, trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] $\frac{1}{2n}\sum_{i=1}^n (f(x_i) - y_i)^2$ from a small initialization. Let the activation have [[Multiplicity of an activation function|multiplicity]] $\mu$, so that $\varphi(z) = c z^\mu + O(z^{\mu+1})$ near $0$ with $c = \varphi^{(\mu)}(0)/\mu! \neq 0$. In the initial stage the residuals $r_i = f(x_i) - y_i$ keep their value at the start, $r_i = -y_i$ to leading order, and at leading order in the weights the orientation $u_j = w_j / \lVert w_j \rVert$ of unit $j$ moves as

$$\dot u_j = s_j \, \lvert a_j c \rvert \, \lVert w_j \rVert^{\mu - 2} \operatorname{grad} \Psi(u_j), \qquad \Psi(u) = -\frac{1}{n} \sum_{i=1}^n r_i \, (u \cdot x_i)^\mu,$$

where $s_j$ is the sign of $a_j c$ and $\operatorname{grad} \Psi(u) = \nabla \Psi(u) - (u \cdot \nabla \Psi(u))\, u$ is the gradient of $\Psi$ along the unit sphere $\mathbb{S}^{d-1}$. Up to a change of time, the orientation climbs $\Psi$ when $s_j = 1$ and descends it when $s_j = -1$, and the unit grows while $s_j \Psi(u_j) > 0$. Call an orientation **condensed** if it is a strict local maximum of $\Psi$ on the sphere at which $\Psi > 0$, or a strict local minimum at which $\Psi < 0$: an orientation at which a unit's input weight stops turning, to which it comes back when moved a little, and along which it grows.

For $\mu = 2$, whatever the input dimension $d$, the inputs and the residuals, there are **at most four condensed orientations**, twice the multiplicity. With the symmetric matrix $Q = -\frac{1}{n}\sum_{i=1}^n r_i \, x_i x_i^\top$, they are $\pm v$ if the largest eigenvalue of $Q$ is simple and positive, $v$ a unit eigenvector of it, and $\pm v'$ if the smallest eigenvalue is simple and negative, $v'$ a unit eigenvector of it; there are no others.

> [!notation]
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin.
> - $a_j$ — the output weight of hidden unit $j$.
> - $c$ — the leading coefficient of the activation at the origin, $\varphi^{(\mu)}(0)/\mu!$.
> - $r_i$ — the residual $f(x_i) - y_i$ of example $i$.
> - $u_j$ — the orientation $w_j / \lVert w_j \rVert$ of the input weight of unit $j$; $u$ is a point of the unit sphere.
> - $s_j$ — the sign of $a_j c$.
> - $\Psi$ — the form of degree $\mu$ that the inputs and the residuals define, $\Psi(u) = -\frac{1}{n}\sum_{i} r_i (u \cdot x_i)^\mu$, whose gradient along the sphere moves the orientations.
> - $\operatorname{grad}$ — the gradient of a function along the unit sphere: the gradient with its component along $u$ removed.
> - $Q$ — the symmetric matrix $-\frac{1}{n}\sum_{i} r_i \, x_i x_i^\top$, for which $\Psi(u) = u^\top Q u$ when $\mu = 2$.
> - $v$ — a unit eigenvector of the largest eigenvalue of $Q$; with a prime, one of the smallest.
> - $q$ — an eigenvalue of $Q$; with a prime, another one.
> - $z$ — a unit vector orthogonal to an orientation $u$, along which the orientation is moved.
> - $\tau$ — the angle by which an orientation is turned along a great circle of the sphere.

## Proof

*The leading-order field.* The gradient of the loss in the input weight of unit $j$ is $\frac{a_j}{n}\sum_i r_i \varphi'(w_j \cdot x_i)\, x_i$. To leading order $\varphi'(z) = \mu c z^{\mu-1}$, and with $w_j = \lVert w_j \rVert u_j$ and $\nabla \Psi(u) = -\frac{\mu}{n}\sum_i r_i (u \cdot x_i)^{\mu-1} x_i$,

$$\dot w_j = -\frac{a_j \mu c}{n} \sum_{i} r_i (w_j \cdot x_i)^{\mu-1} x_i = a_j c \, \lVert w_j \rVert^{\mu-1} \nabla \Psi(u_j).$$

The orientation moves as $\dot u_j = (\dot w_j - (\dot w_j \cdot u_j) u_j)/\lVert w_j \rVert$, which is the displayed field. The amplitude moves as $\frac{\mathrm{d}}{\mathrm{d}t}\lVert w_j \rVert = u_j \cdot \dot w_j = \mu \, a_j c \, \lVert w_j \rVert^{\mu-1} \Psi(u_j)$, by Euler's identity $u \cdot \nabla \Psi(u) = \mu \Psi(u)$ for a form of degree $\mu$, and the output weight as $\dot a_j = -\frac{1}{n}\sum_i r_i \varphi(w_j \cdot x_i) = c \lVert w_j \rVert^\mu \Psi(u_j)$, so that $\frac{\mathrm{d}}{\mathrm{d}t}(a_j c) = c^2 \lVert w_j \rVert^\mu \Psi(u_j)$. Where $s_j \Psi(u_j) > 0$, $a_j c$ keeps its sign and grows in size, and so does $\lVert w_j \rVert$; where $s_j \Psi(u_j) < 0$ both shrink and $a_j c$ moves towards $0$. The orientations at which a unit of sign $s_j = 1$ stops turning and grows are thus the strict local maxima of $\Psi$ with $\Psi > 0$, and for $s_j = -1$ the strict local minima with $\Psi < 0$.

*Multiplicity two.* For $\mu = 2$, $\Psi(u) = u^\top Q u$ and $\operatorname{grad} \Psi(u) = 2(Qu - (u^\top Q u)\,u)$, which vanishes exactly when $u$ is a unit eigenvector of $Q$. Let $u$ be one, with eigenvalue $q$, and let $z$ be a unit vector orthogonal to $u$. Along the great circle $u \cos\tau + z \sin\tau$,

$$\Psi(u\cos\tau + z\sin\tau) = q\cos^2\tau + 2\sin\tau\cos\tau\, z^\top Q u + \sin^2\tau\, z^\top Q z = q + (z^\top Q z - q)\sin^2\tau,$$

since $z^\top Q u = q\, z^\top u = 0$. If $Q$ has an eigenvalue $q' > q$, take for $z$ a unit eigenvector of $q'$, which is orthogonal to $u$ because $Q$ is symmetric: $\Psi$ grows along the circle and $u$ is not a local maximum. If $q$ is the largest eigenvalue but not simple, take for $z$ a unit eigenvector of $q$ orthogonal to $u$: $\Psi$ is constant along the circle and $u$ is not a strict local maximum. So a strict local maximum is $\pm v$ for a simple largest eigenvalue, and it is condensed only if $\Psi(\pm v) = q > 0$. Conversely, if the largest eigenvalue $q$ is simple, every unit vector near $v$ is $v\cos\tau + z\sin\tau$ with $z$ a unit vector orthogonal to $v$ and $\tau$ small, and $z^\top Q z$ is at most the second largest eigenvalue, below $q$, so $v$ and $-v$ are strict local maxima. The same argument for $-Q$ gives the minima. There are at most two condensed orientations of each kind, four in all. ∎

## Remarks

- The source proves the bound $2\mu$ for $\mu = 1$ in every dimension, where $\Psi$ is linear and its only condensed orientations are $\pm \sum_i r_i x_i / \lVert \sum_i r_i x_i \rVert$, and for every $\mu$ when the layer's input has one entry and a bias, where $\Psi$ restricted to the circle is a trigonometric polynomial of degree $\mu$ with at most $2\mu$ critical points ([[A layer condenses onto at most twice the multiplicity of its activation]]). This note adds $\mu = 2$ in every dimension. For $\mu \geq 3$ the bound fails as soon as the weight has three entries: [[At leading order an activation of multiplicity three or more can condense onto more than twice its multiplicity orientations]]. At leading order the conjecture therefore holds exactly when $\mu \leq 2$ or the weight has at most two entries.
- The bound is on condensed orientations, not on all the roots of $\mathcal{P}w = 0$ that the source's Proposition 1 counts. For $\mu = 2$ the roots are all the unit eigenvectors of $Q$, $2d$ of them when its eigenvalues are distinct, which is more than four when $d \geq 3$; all but four are saddles of $\Psi$ on the sphere, from which a unit's orientation moves away.
- A hidden bias is the weight of an input entry that is always $1$: the statement holds for it with $d + 1$ entries in place of $d$.
- When the largest or the smallest eigenvalue of $Q$ is not simple, the units of that sign do not condense onto isolated orientations at all: $\Psi$ is largest on a whole sphere of eigenvectors, and the orientations stop anywhere on it.
- The statement is at the same order as the source's: the residuals are those of the start of training and the activation is replaced by $c z^\mu$, which is what [[Valid leading-order Taylor expansion of the activation]] and [[Small initialization of the weights]] provide over the initial stage.

> [!notation]
> - $\mathcal{P}$ — the operator that removes the component of a vector along its own direction: $\mathcal{P}w = \dot w - u(\dot w \cdot u)$.
