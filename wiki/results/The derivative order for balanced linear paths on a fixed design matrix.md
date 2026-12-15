---
type: result
summary: "For a fixed real design with a positive interpolant and nonzero initial residual correlations, a depth-dependent power of the number of paths suffices for prediction."
kind: theorem
rigor: proved
assumes: ["[[Balanced linear paths for a fixed design matrix]]", "[[A strictly positive linear interpolant]]", "[[Every column correlates with the initial residual]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use [[Balanced linear paths for a fixed design matrix]] with [[A strictly positive linear interpolant]] and [[Every column correlates with the initial residual]]. Run [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the [[Squared loss|squared errors]] and take the [[Infinite training time|limit in training time]] at each width.

The parameters converge and the limiting predictor interpolates. For any fixed tolerance $\varepsilon>0$, give the $k$ largest initial values in **each** group with multiplicities, for $0\le k\le M$. Write $Q_\varepsilon$ for the [[Derivative order for predicting an unseen output]] at $x'$. Then $Q_\varepsilon=0$ at $L=2$, and for $L\ge3$,

$$\boxed{\quad 1+Q_\varepsilon\le
C\left(\frac{M}{k+1}\right)^{(L-2)/(2L)}.\quad}$$

The constant $C$ may depend on the fixed design, labels, depth, probe and tolerance. It is uniform over widths, counts $k$ and admissible starts. The same bound suffices for agreement of **all** limiting coefficients to within $\varepsilon$ in maximum norm. The observations are exact.

> [!notation]
> - $\varepsilon$, $Q_\varepsilon$, $C$ — tolerance, least order for the given observations and a width-independent constant.

## Proof

**Gradient flow in the space of training residuals.** Write $a=L-2$. Let $u$ start at zero with $\dot u=y-XA(t)$ and put $s=X^\top u$. The factor derivative on a path from coordinate $j$ is $\dot s_j$ times the product of all the other factors of the path. Thus the factors stay equal by uniqueness. Solving $\partial_v g_v=g_v^{L-1}$ gives

$$g_v(z)=
\begin{cases}
z(1-a v z^a)^{-1/a},&a>0,\\
z\exp(v),&a=0.
\end{cases}
\qquad P_j(v)=\frac1M\sum_i g_v(z_{ji})^L,\qquad A_j(t)=P_j(s_j(t)).$$

Use the interval before the first pole for each $P_j$, the whole real line at depth two. The vector $u$ stays in the column space of $X$ since $y=X\rho$. There its equation is negative gradient flow for

$$\Psi(u)=\sum_{j=1}^d\int_0^{s_j}(P_j(v)-\rho_j)\,\mathrm{d}v.$$

Each summand is strictly convex in $s_j$. Toward negative infinity it diverges, since $\rho_j>0$ and

$$\int_{-\infty}^0 P_j(v)\,\mathrm{d}v
=\frac1{2M}\sum_i z_{ji}^2\le z_+^2/2$$

by differentiating $g_v^2$. At a finite right endpoint at least one term of $P_j$ has a pole of exponent $\gamma=L/a>1$, and at depth two growth on the right is exponential. Thus the primitive diverges also at that end.

On the column space of $X$ the map $X^\top$ is injective. The potential has compact sublevel sets inside the domain and a unique minimizer there. Its Hessian on the sublevel $\Psi\le0$ is uniformly positive definite on that space, since every $P'_j$ is positive and continuous, and the sublevel is compact. The bound here can depend on the initialization. The flow stays in this convex sublevel and is global. Differentiating the squared distance to the minimizer bounds its derivative by a negative constant times itself by the Hessian bound along the joining segment. This gives convergence, hence finite weight limits. At the minimizer the gradient $XA-y$ is in the column space and vanishes. We write $s$ and $A$ without time arguments below for the terminal values unless specified.

> [!notation]
> - $a$, $\gamma$ — depth minus two and, for $a>0$, the exponent of the denominator.
> - $u$, $s$, $v$ — integrated residual, its image under the transpose of the design, and a scalar argument.
> - $g_v$, $P_j$, $\Psi$ — factor at a given argument, coefficient response of group $j$, and potential.

**The information in a derivative.** At depth two, $P_j(v)=A_j(0)\exp(2v)$, hence the initial function fixes the dynamics. Take $a>0$ from now on. For $h\ge0$,

$$P_j^{(h)}(0)=
\left(\prod_{i=0}^{h-1}(L+ia)\right)
\frac1M\sum_i z_{ji}^{L+ah}.$$

The identity follows by repeated differentiation. Matching functions on every input through derivative order $q$ means matching all coefficients through that order. The values of $s^{(h)}(0)$ for $h\ge1$ follow from the coefficients through order $h-1$. At order $h$ the only term involving $P_j^{(h)}(0)$ in the composition is $P_j^{(h)}(0)\dot s_j(0)^h$, with nonzero multiplier by the initial correlation condition. Therefore matching the functions through order $q$ is equivalent by induction to matching the displayed moments in each group for $0\le h\le q$.

**Bounds independent of width.** Since $s_j<1/(a z_-^a)$, each summand of $\Psi$ at a nonnegative $s_j$ is bounded below by $-\rho_j/(a z_-^a)$. At a negative $s_j$ it is at least $\rho_j|s_j|-z_+^2/2$. Using $\Psi\le0$ bounds every $|s_j|$ by a constant $D$ independent of width and initialization.

Even when $X$ has mixed signs, the coefficients $A_j$ admit a common finite upper bound $U\ge1$. To see this, for each nonzero sign pattern attained by the row space of $X$, choose one representative $\beta$ **in that space** of $\ell_1$ norm one. Retain zeros in the sign patterns. There are only finitely many patterns, so every nonzero coordinate of every representative has absolute value at least some $\tau>0$.

If $s_j\le0$ then $0<A_j\le z_+^L$. Otherwise use the representative with the signs of $s$. The identity $\beta^\top(A-\rho)=0$ follows from interpolation. Every term is bounded below by $-\lvert \beta_j\rvert\max(\lVert \rho\rVert_\infty,z_+^L)$, using positivity of $A$ on the positive signs and the preceding upper bound on the negative ones. Hence each term is bounded above by the same maximum without the factor $\lvert \beta_j\rvert$. Dividing by $\beta_j\ge\tau$ at a positive sign proves the assertion.

> [!notation]
> - $h$, $q$ — derivative index and largest matched order.
> - $D$, $U$ — bounds on the absolute terminal arguments and coefficients.
> - $\beta$, $\tau$ — normalized representative of a sign pattern and lower bound on the magnitudes of its nonzero entries.

**Compare both response functions where they are finite.** Use a tilde for a second matched start. At each coordinate separately take $v=\min(s_j,\tilde s_j)$. This choice need not itself come from a single vector of integrated residuals. Both $P_j(v)$ and $\tilde P_j(v)$ are at most $U$ by monotonicity.

If $k=M$ the response functions are already identical. Otherwise remove the matched largest $k$ initial path values in each group. At any remaining value $z$ at least $k+1$ original values in that group are at least as large. Since $g_v(z)$ increases in $z$, we have

$$\frac{k+1}{M}z^L(1-a v z^a)^{-\gamma}\le U,\qquad
\delta:=z_-^a\left(\frac{k+1}{MU}\right)^{1/\gamma}
\le 1-a v z^a\le 1+aDz_+^a.$$

Use the relative polynomial approximation proved in [[Depth determines how many initial derivatives predict the final function in a parallel linear network]], scaling the argument by the constant right endpoint. On this interval a polynomial of degree at most a constant times $\delta^{-1/2}$ approximates the negative power with relative error at most any fixed $0<\xi<1$, with the constant allowed to depend on $\xi$. Multiply by $z^L$ and evaluate at $1-a v z^a$. The sums over remaining paths then agree for $q$ at least the degree, by the moment identities and the removal of identical values. The total absolute error in each average is at most $U\xi$. Adding back the common terms gives

$$|P_j(v)-\tilde P_j(v)|\le 2 U\xi.$$

**Pass to the two terminal arguments.** Put $\Delta=A-\tilde A$. When $s_j=\tilde s_j$ we have $|\Delta_j|\le 2U\xi$. When $s_j>\tilde s_j$ monotonicity gives $\Delta_j\ge-2U\xi$, and when $s_j<\tilde s_j$ it gives $\Delta_j\le2U\xi$. If the arguments differ anywhere, take the representative $\beta$ of the signs of $s-\tilde s$. Then

$$\beta^\top\Delta=0,\qquad \beta_j\Delta_j\ge-2U\xi|\beta_j|.$$

Thus each summand is at most $2U\xi$ as well. On all coordinates $|\Delta_j|\le 2U\xi/\tau$. Choose $\xi$ small enough that this last bound times $\max(1,\lVert x'\rVert_1)$ is at most $\varepsilon$. Rounding the degree up and enlarging the constant to include $k=M$ proves the bound. ∎

> [!notation]
> - $\delta$, $\xi$, $\Delta$ — lower endpoint for polynomial approximation, relative accuracy and terminal coefficient difference.

## Remarks

No common residual direction or common scalar clock is used in the comparison. The sign argument can give a large constant for a poorly conditioned design. This proof gives no uniform bound as the design changes. When the probe belongs to the row space, interpolation alone fixes its prediction and the least order is zero.
