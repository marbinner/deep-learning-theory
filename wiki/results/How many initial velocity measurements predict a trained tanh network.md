---
type: result
summary: "For a zero-readout tanh network trained on one example, twice the number of initial hidden coordinates plus one exact Gaussian velocity measurements suffice almost surely for all starts, and one fewer can fail."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[One training direction and an orthogonal test direction]]", "[[Exact initial velocities at independent Gaussian inputs]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[A fully connected tanh network with zero output weights]] of width $m$ in dimension $d\ge2$, with [[One training direction and an orthogonal test direction]]. Run [[Gradient flow (definition)|gradient flow]] on half the [[Squared loss|squared error]] and predict at [[Infinite training time|convergence]]. Use [[Exact initial velocities at independent Gaussian inputs]]. The initial output is known to be zero.

Write $D=md$, the number of free initial coordinates, $F(U,x)$ for the velocity at $x$ and $G(U)$ for the trained answer at $e_2$. For $0\le\varepsilon\le1/2$ consider the event that the following implication holds **simultaneously for all admissible starts** $U,\tilde U$,

$$F(U,z_i)=F(\tilde U,z_i)\quad(1\le i\le N)
\quad\Longrightarrow\quad
|G(U)-G(\tilde U)|\le\varepsilon.$$

The least $N$ for which the event has probability one is

$$\boxed{\qquad N=2md+1.\qquad}$$

At this count the measurements in fact determine the whole trajectory of output functions. At $2md$ there is a nonempty open set of measurement tuples where even the one test answer is ambiguous by more than $1/2$. The failing starts may depend on the tuple. This is a threshold for probability-one success, with no claim of probability-one failure below it.

> [!notation]
> - $F$, $G$, $\varepsilon$, $\tilde U$ — initial velocity, trained test answer, allowed gap and competing start.

## Proof

By [[A single training example and the initial velocity of a tanh network]], all starts converge and interpolate, $G$ is continuous and

$$m^2 F(U,x)=\sum_j \tanh(u_j^{(1)})\tanh(u_j^\top x).$$

**Upper bound.** This is an application of the finite witness theorem of [[amir2023neural]] (Theorem 3.4). The formula for $F$ extends analytically to all $D$ real coordinates. Here is also the dimension argument in the form we need for both orders of quantifiers.

Suppose a jointly real analytic scalar function $\Phi(\zeta,x)$ depends on $k$ free parameters in an open set and $x\in\mathbb{R}^d$. For almost every $N$-tuple with $N>k$, vanishing at its points forces $\Phi(\zeta,\cdot)$ to vanish identically for every parameter that fits those zeros. Indeed consider the parameter and point tuples for which all evaluations vanish but the function of $x$ is nonzero somewhere. At each evaluation point some finite-order spatial derivative is nonzero, by real analyticity and connectedness. Take a derivative of minimal such order, necessarily positive. Removing one differentiation gives a derivative that vanishes there and has a nonzero partial derivative in the removed coordinate.

Choose these lower derivatives and coordinates for all $N$ points. Their equations, one per point, have independent differentials since the Jacobian in the selected spatial coordinates is diagonal with nonzero entries. By the implicit function theorem their regular zero set is locally a smooth graph of dimension $k+Nd-N$. There are countably many derivative choices, and a countable chart cover suffices for each by second countability. Projection onto the measurement points has Lebesgue measure zero if $k<N$. For clarity, restrict each graph parametrization to countably many compact boxes in its open domain. The projection there is Lipschitz, and dividing the boxes into cubes of side $1/J$ bounds the outer volume of the image by a constant times $J^{k-N}$ as $J$ grows.

Apply this argument to $F(U,x)-F(\tilde U,x)$ with $k=2D$. The Gaussian law has a density. Equality of the full velocity functions gives equality of the trained predictions by the preceding result.

> [!notation]
> - $\Phi$, $\zeta$, $J$ — analytic family, parameter and refinement index of the cover.

**A pair with a large test gap.** We will find two starts and $2D$ locations at which the velocities agree, with invertible Jacobian of the differences in the $2D$ initial coordinates. This makes the ambiguity persist when the locations move.

In the first start take one vector $e_1$ and $m-1$ small positive multiples of $e_1$. In the second take one vector $\beta e_1+e_2$, where $0<\beta<1$, and $m-1$ further small positive multiples of $e_1$. Take the axial slopes $\alpha_i$ of all $2m-1$ vectors parallel to $e_1$ to be pairwise distinct. Give them signs $s_i=1$ for the first network and $s_i=-1$ for the second. Put

$$r_i(v)=\tanh(\alpha_i v),\qquad
Y(v)=\sum_i \frac{s_i\tanh(\alpha_i)}{\tanh(\beta)}\,r_i(v).$$

Take the small slopes sufficiently small for two properties to hold. First, $Y(+\infty)>1$, since as the small slopes tend to zero this value tends to $\tanh(1)/\tanh(\beta)>1$. Second, the test gap exceeds $1/2$. The first test answer is zero. In the limiting second start only the exceptional vector learns. Its final readout divided by $m$ is at least one by interpolation, so its test answer is at least $\tanh(1)>1/2$. Continuity at that limiting start follows from the scalar equations in the initial velocity result.

On a surface near zero the velocities coincide. Let the first two coordinates be

$$x^{(1)}=v,\qquad x^{(2)}=\operatorname{arctanh}(Y(v))-\beta v,$$

and let the others be free. Indeed the exceptional activation is $Y(v)$ here.

> [!notation]
> - $\beta$, $\alpha_i$, $s_i$, $v$, $r_i$, $Y$ — first coordinate of the exceptional weight, axial slopes, signs, free first input coordinate, axial activations (or $r_u$ at a general weight $u$) and exceptional activation.
> - $\operatorname{arctanh}$ — inverse hyperbolic tangent.

**Independence on the surface.** At a hidden vector $u$, the gradient in its coordinates of its term in $m^2F$ is

$$(1-\tanh^2(u^{(1)}))\,r_u e_1+\tanh(u^{(1)})(1-r_u^2)x,\qquad
r_u=\tanh(u^\top x).$$

Suppose there is a linear relation between the $2D$ scalar entries of the combined gradient in the two starts throughout a neighbourhood on this surface. Absorb the signs of the difference into the coefficients. Substitution gives

$$P_0(v)+vP_1(v)+\operatorname{arctanh}(Y(v))P_2(v)
+\sum_{j=3}^d x^{(j)}P_j(v)=0.$$

Here $P_0$ is a linear combination of the $r_i$ since $Y$ is one. Each other $P_j$ is a linear combination of

$$1-r_i^2\quad(1\le i\le 2m-1),\qquad 1-Y^2.$$

For $P_2$ the coefficients are the second-coordinate coefficients of the relation multiplied by the corresponding nonzero $\tanh(u^{(1)})$. For $P_1$ subtract $\beta$ times the second-coordinate coefficient from the first before multiplying. For $j\ge3$ only the corresponding coordinate enters.

Varying the free coordinates sets $P_j=0$ for $j\ge3$. The remaining identity continues to the first positive $v$ at which $|Y(v)|=1$, approaching it from below in $v$. Such a point exists since $Y(0)=0$ and $Y(+\infty)>1$. The inverse hyperbolic tangent has a logarithmic divergence there, because $1-Y^2$ has a zero of finite positive order. If $P_2$ were not identically zero, the quotient $-(P_0+vP_1)/P_2$ of real analytic functions would have this divergence. It can only have a removable singularity or a pole. Hence $P_2=0$ and $P_0+vP_1=0$ on the entire real axis by analyticity.

The functions listed above are independent. Indeed $1-Y^2$ has a nonzero limit at infinity and the others vanish with distinct leading rates $4\exp(-2\alpha_i v)$. This eliminates all coefficients in $P_2$ and in the $P_j$ for $j\ge3$. In $P_1$ the coefficient on $1-Y^2$ is zero too, by boundedness of $P_0$ and passage to infinity after division by $v$. What remains is a relation between the $r_i$ and the $v(1-r_i^2)$. The constants from the $r_i$ must sum to zero. Subtract those constants and divide by the slowest exponential $\exp(-2\alpha_{\min}v)$. The two surviving contributions are a constant and a linear term with respective multipliers $-2$ and $4v$, up to terms tending to zero. Both coefficients vanish. Iteration eliminates every coefficient, in particular those in $P_1$. This leaves no nontrivial relation.

> [!notation]
> - $P_j$, $\alpha_{\min}$ — coefficient functions in the relation and least remaining axial slope.

**Persistence.** The rows of the Jacobian as we range over the surface span $\mathbb{R}^{2D}$. Choose $2D$ points giving a basis. The velocity differences vanish and their Jacobian in the two starts is invertible. The implicit function theorem gives a nearby pair of starts solving those equations for each nearby point tuple. By continuity the first coordinates remain positive and the test gap stays above $1/2$. This open neighbourhood has positive Gaussian probability. Discarding any suffix of the observations cannot remove an ambiguity, giving the same obstruction for all smaller counts. ∎

## Remarks

For one reference start fixed before sampling, see [[A fixed tanh network needs fewer velocity measurements than a uniform guarantee]]. For related work on observing static networks see [[sarangi2026finite]] and [[grohs2026full]]. Here the quantity of interest is a trained answer and the observed scalar at each input is a time derivative at initialization. No stability under measurement noise is claimed.
