---
type: result
summary: "At leading order in a small initialization, a two-layer network whose activation has multiplicity three or more condenses, on some training sets with three-entry inputs, onto more than twice the multiplicity orientations."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
assumes: ["[[Small initialization of the weights]]", "[[Valid leading-order Taylor expansion of the activation]]", "[[Gradient flow (definition)]]", "[[Squared loss]]"]
independent-of: ["regime"]
contradicts: ["[[Maximal number of condensed orientations is twice the multiplicity of the activation]]"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Multiplicity of an activation function]]", "[[Condensation of hidden weights]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Take a [[Two-layer network (definition)|network with one hidden layer]] of $m$ units, $f(x) = \sum_{j=1}^m a_j \varphi(w_j \cdot x)$ with $x \in \mathbb{R}^d$, trained by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] from a small initialization, with an activation of [[Multiplicity of an activation function|multiplicity]] $\mu$: $\varphi(z) = c z^\mu + O(z^{\mu+1})$ near $0$, $c \neq 0$. At leading order, as in [[At leading order an activation of multiplicity two condenses onto at most four orientations in every dimension]], the orientation $u_j = w_j / \lVert w_j \rVert$ of unit $j$ follows, up to a change of time, the gradient flow on the unit sphere $\mathbb{S}^{d-1}$ of $s_j \Psi$, with $s_j$ the sign of $a_j c$ and

$$\Psi(u) = -\frac{1}{n}\sum_{i=1}^n r_i \,(u \cdot x_i)^\mu = \frac{1}{n}\sum_{i=1}^n y_i \,(u \cdot x_i)^\mu$$

at the start of training, where the residuals are $r_i = -y_i$. The **condensed** orientations are the strict local maxima of $\Psi$ on the sphere at which $\Psi > 0$ and the strict local minima at which $\Psi < 0$: there a unit's input weight stops turning, comes back when moved a little, and grows. Then, for every $\mu \geq 3$:

1. For every $d \geq 3$ there is a finite training set whose $\Psi$ has at least $2\mu + 2$ condensed orientations, more than twice the multiplicity. Each is a nondegenerate extremum, so it attracts every orientation near it, and the training sets with at least $2\mu + 2$ condensed orientations form an open set.
2. For $\mu = 3$ and $d = 3$, the four inputs at the corners $(1,1,1)$, $(1,-1,-1)$, $(-1,1,-1)$, $(-1,-1,1)$ of a regular tetrahedron, divided by $\sqrt{3}$, each with the label $1$, give $\Psi(u) = \frac{2}{\sqrt 3}\, u_1 u_2 u_3$. Its condensed orientations are the four inputs, maxima with $\Psi = \frac{2}{9}$, and their opposites, minima with $\Psi = -\frac{2}{9}$: eight, where twice the multiplicity is six.
3. The $d$ unit vectors of $\mathbb{R}^d$, each with the label $1$, give $2d$ condensed orientations, the unit vectors and their opposites. The number of condensed orientations is therefore not bounded by any function of $\mu$.
4. With a hidden bias, a constant input entry $1$, item 1 holds as soon as the input has two entries.

> [!notation]
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin.
> - $a_j$ — the output weight of hidden unit $j$.
> - $c$ — the leading coefficient of the activation at the origin, $\varphi^{(\mu)}(0)/\mu!$.
> - $r_i$ — the residual $f(x_i) - y_i$ of example $i$.
> - $u_j$ — the orientation $w_j / \lVert w_j \rVert$ of the input weight of unit $j$; $u$ is a point of the unit sphere, with entries $u_1, \dots, u_d$.
> - $s_j$ — the sign of $a_j c$.
> - $\Psi$ — the form of degree $\mu$ that the inputs and the residuals define, whose gradient along the sphere moves the orientations; with a subscript, one of the two forms in three variables built in the proof, the one with $2\mu$ condensed orientations on the equator and the one with $\varepsilon u_3^\mu$ added to it.
> - $\varepsilon$ — a small positive number, the weight of $u_3^\mu$ in $\Psi_\varepsilon$.
> - $\rho$, $\alpha$ — polar coordinates in the plane of the first two entries: $(u_1, u_2) = \rho(\cos\alpha, \sin\alpha)$.
> - $\beta$ — a multi-index of $d$ non-negative integers that sum to $\mu$, and $u^\beta = u_1^{\beta_1}\cdots u_d^{\beta_d}$ the monomial it names.
> - $\kappa_i$ — the coefficient of the power $(v_i \cdot u)^\mu$ in a sum of such powers.
> - $v$ — a vector of $\mathbb{R}^d$ whose power $(v \cdot u)^\mu$ is a form of degree $\mu$; with an index, the $i$-th of the vectors whose powers make up a form.
> - $U$ — a non-empty open set of $\mathbb{R}^d$ from which these vectors are taken.
> - $\chi$ — a linear map from the forms of degree $\mu$ to the real numbers.
> - $J$ — the $3 \times 3$ matrix whose entries are all $1$.
> - $\bar u$, $z$, $\tau$ — a unit vector $u$ of $\mathbb{R}^d$ written as $\bar u\cos\tau + z\sin\tau$, with $\bar u$ a unit vector in the first three entries and $z$ a unit vector in the others.
> - $e_k$ — the $k$-th unit vector of $\mathbb{R}^d$.
> - $g$ — the polynomial $u_1u_2u_3$ on the sphere of $\mathbb{R}^3$.
> - $\vartheta$ — a scalar multiplier in the equation for a critical point on the sphere.

## Proof

*Every form is a $\Psi$.* Let $U$ be a non-empty open set of $\mathbb{R}^d$. The powers $(v \cdot u)^\mu$ with $v \in U$ span the space of all forms of degree $\mu$ in $d$ variables. Otherwise a non-zero linear map $\chi$ on that space would vanish on all of them; writing $\chi_\beta = \chi(u^\beta)$ for the monomials, $\chi\bigl((v\cdot u)^\mu\bigr) = \sum_{\beta} \frac{\mu!}{\beta_1!\cdots\beta_d!}\, \chi_\beta\, v^\beta$ is a polynomial in $v$ that vanishes on $U$, so all its coefficients vanish and $\chi = 0$. As the space has finite dimension, every form of degree $\mu$ is a finite sum $\sum_{i=1}^n \kappa_i (v_i \cdot u)^\mu$ with $v_i \in U$, which is the $\Psi$ of the training set with inputs $x_i = v_i$ and labels $y_i = n\kappa_i$.

*Item 1 for $d = 3$.* Let $\Psi_0(u) = \rho^\mu \cos(\mu\alpha)$, the real part of $(u_1 + \mathrm{i}\, u_2)^\mu$, a form of degree $\mu$. On the sphere, near the equator $u_3 = 0$, take $u_3$ and $\alpha$ as coordinates: $\Psi_0 = (1 - u_3^2)^{\mu/2} \cos(\mu\alpha)$. At $u_3 = 0$ and $\alpha = 2\pi k/\mu$ it is $1 - \frac{\mu}{2} u_3^2 - \frac{\mu^2}{2}(\alpha - \frac{2\pi k}{\mu})^2$ up to terms of third order: $\mu$ nondegenerate maxima with $\Psi_0 = 1$. At $\alpha = (2k+1)\pi/\mu$ there are likewise $\mu$ nondegenerate minima with $\Psi_0 = -1$. Let $\Psi_\varepsilon = \Psi_0 + \varepsilon u_3^\mu$ with $\varepsilon > 0$ small. Nondegenerate critical points persist under a small change of the function, as critical points of the same kind with nearly the same values (implicit function theorem): $\Psi_\varepsilon$ keeps $\mu$ strict maxima with $\Psi_\varepsilon > 0$ and $\mu$ strict minima with $\Psi_\varepsilon < 0$ near the equator. Near the north pole, $u_3 = (1-\rho^2)^{1/2}$ and, since $(1-\rho^2)^{\mu/2} \leq 1 - \rho^2$ for $\mu \geq 2$,

$$\Psi_\varepsilon = \varepsilon (1-\rho^2)^{\mu/2} + \rho^\mu\cos(\mu\alpha) \leq \varepsilon - \varepsilon\rho^2 + \rho^\mu < \varepsilon \quad \text{for } 0 < \rho^{\mu-2} < \varepsilon :$$

the north pole is a strict maximum with $\Psi_\varepsilon = \varepsilon > 0$, and a nondegenerate one, because in the coordinates $u_1, u_2$ the function is $\varepsilon - \frac{\varepsilon\mu}{2}(u_1^2 + u_2^2)$ up to terms of third order, $\rho^\mu$ being of order at least three. At the south pole $u_3^\mu = (-1)^\mu (1-\rho^2)^{\mu/2}$: for odd $\mu$ the same bound makes it a strict minimum with $\Psi_\varepsilon = -\varepsilon < 0$, for even $\mu$ a strict maximum with $\Psi_\varepsilon = \varepsilon > 0$. Either way the poles add two condensed orientations to the $2\mu$ near the equator. By the first step, $\Psi_\varepsilon$ is the $\Psi$ of a finite training set.

*Item 1 for $d > 3$.* Take the same form, which depends on the first three entries only. A unit vector near a point $\bar u$ of the sphere in those entries is $\bar u\cos\tau + z\sin\tau$, with $z$ a unit vector in the other entries and $\tau$ small, and $\Psi(\bar u\cos\tau + z\sin\tau) = \cos^\mu\tau\, \Psi(\bar u)$. At a strict maximum $\bar u$ with $\Psi(\bar u) > 0$ this is at most $\Psi(\bar u)$, with equality only at $\tau = 0$: the maximum stays strict in $\mathbb{R}^d$, and nondegenerate, as the second derivative in $\tau$ is $-\mu\Psi(\bar u) < 0$ and the mixed derivatives vanish at $\tau = 0$. The same holds for the minima with $\Psi < 0$.

*Item 1, the open set.* The coefficients of $\Psi$ depend continuously on the inputs and the labels, and nondegenerate extrema persist under a small change of the coefficients with values of the same sign, so a training set near one with $2\mu + 2$ nondegenerate condensed orientations has at least as many.

*Item 2.* Write $g = u_1u_2u_3$. Each corner $x_k$ has entries $\pm 1/\sqrt 3$ and $\sum_k x_k = 0$. Expanding $(x_k \cdot u)^3$, the terms in $u_l^3$ and in $u_l^2 u_{l'}$ carry the factors $\sum_k x_{k,l}^3$ and $\sum_k x_{k,l}^2 x_{k,l'} = \frac{1}{3}\sum_k x_{k,l'}$, which vanish because each entry is $+1/\sqrt3$ at two corners and $-1/\sqrt3$ at the other two; the term in $u_1u_2u_3$ has the factor $6\sum_k x_{k,1}x_{k,2}x_{k,3} = 6 \cdot 4/(3\sqrt3)$. So $\Psi = \frac14 \sum_k (x_k\cdot u)^3 = \frac{2}{\sqrt3}\, g$. At a critical point on the sphere, $\nabla g = (u_2u_3, u_1u_3, u_1u_2) = \vartheta u$, and the inner product with $u$ gives $\vartheta = 3g$. If $g \neq 0$, then $u_2u_3 = 3g u_1$ times $u_1$ gives $u_1^2 = \frac13$, and likewise for $u_2$ and $u_3$: the eight points $(\pm1,\pm1,\pm1)/\sqrt3$. If $g = 0$, two of the products $u_2u_3, u_1u_3, u_1u_2$ vanish with the third, so two entries are $0$: the six points $\pm e_k$, at which $\Psi = 0$, so they are not condensed. Of the eight, the four with $g > 0$ are the corners, where $\Psi = \frac{2}{\sqrt 3}\cdot\frac{1}{3\sqrt3} = \frac29$, and the four with $g < 0$ their opposites. At a corner $x_k$ the second derivative of $\Psi$ along the sphere is $\nabla^2 \Psi - (x_k \cdot \nabla\Psi)\, I$ on the plane orthogonal to $x_k$. With $\nabla^2 g$ the matrix of zeros on the diagonal and $u_3, u_2, u_1$ off it, at $x_1 = (1,1,1)/\sqrt3$ this is $\frac{2}{\sqrt3}\cdot\frac{1}{\sqrt3}(J - I) - \frac{2}{3} I$, and $J$ vanishes on that plane, so it is $-\frac43$ there: a nondegenerate maximum. The other corners follow by the symmetries that change the signs of two entries, which permute the corners and leave $g$ unchanged, and the opposites by $\Psi(-u) = -\Psi(u)$. So exactly eight orientations are condensed.

*Item 3.* Here $\Psi(u) = \frac1d\sum_k u_k^\mu$. Near $e_k$, a unit vector is $e_k\cos\tau + z\sin\tau$ with $z$ a unit vector orthogonal to $e_k$, and as $\sum_l \lvert z_l\rvert^\mu \leq \sum_l z_l^2 = 1$,

$$\Psi(e_k\cos\tau + z\sin\tau) \leq \frac{1}{d}\left(\cos^\mu\tau + \lvert\sin\tau\rvert^\mu\right) = \frac{1}{d}\left(1 - \frac{\mu}{2}\tau^2 + O(\tau^3)\right) < \frac1d$$

for small $\tau \neq 0$, as $\mu \geq 3$: $e_k$ is a strict maximum with $\Psi = \frac1d > 0$. For odd $\mu$, $\Psi(-u) = -\Psi(u)$ makes $-e_k$ a strict minimum with $\Psi = -\frac1d < 0$; for even $\mu$, $\Psi(-u) = \Psi(u)$ makes it a strict maximum with $\Psi = \frac1d$. Either way the $2d$ orientations $\pm e_k$ are condensed.

*Item 4.* With a bias the weight multiplies $(x, 1)$, a vector of $d+1$ entries whose last one is $1$. A form $\sum_i \kappa_i (v_i\cdot u)^\mu$ with every $v_i$ in the open set where the last entry is not $0$ is the $\Psi$ of the inputs $x_i$, the first $d$ entries of $v_i$ divided by its last entry, with labels $n\kappa_i$ times the $\mu$-th power of that entry. By the first step every form is such a sum, and the construction of item 1 needs only $d + 1 \geq 3$. ∎

## Remarks

- This refutes the conjecture at the order at which the source proves its two cases: the source counts the roots of the leading-order direction field ([[A layer condenses onto at most twice the multiplicity of its activation]]), and the condensed orientations here are among those roots. The tetrahedron has fourteen roots, the eight condensed orientations and the six saddles $\pm e_k$. Together with [[At leading order an activation of multiplicity two condenses onto at most four orientations in every dimension]], the bound $2\mu$ holds at leading order exactly when $\mu \leq 2$ or the weight has at most two entries.
- The source's proof for a layer with one input and a bias is the case of a weight with two entries, where $\Psi$ on the circle is a trigonometric polynomial of degree $\mu$; a third entry gives $\Psi$ room for more extrema, and item 1 places two at the poles.
- Training the network itself, by Adam from a small initialization as in the source's experiments, does reach the eight orientations of item 2: [[Trained by Adam from a small initialization a two-layer network with an activation of multiplicity three condenses onto eight orientations]].
- The source's experiments did not show more than $2\mu$ orientations: on a one-dimensional input with a bias, and on 80 points of a function of five variables drawn uniformly from a box, it found $\mu$ lines, $2\mu$ orientations, for $\mu = 1, 2, 3$ ([[zhou2021condensation]], Sections 4.3 and 4.4, with $\tanh$, $x\tanh(x)$ and $x^2\tanh(x)$). Item 1 shows that the training sets with more form an open set, not a set of special cases; which data distributions produce them is not settled here.
- The statement is about two-layer networks. The source states the conjecture for any layer of a deeper network as well, where the residual of each example is weighted by what the later layers do with the unit's output; one counterexample in a two-layer network is enough to refute the general statement.
