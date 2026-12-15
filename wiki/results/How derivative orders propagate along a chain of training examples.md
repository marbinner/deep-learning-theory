---
type: result
summary: "When just the first example has a nonzero initial residual, the derivative order at which each subsequent residual integral starts obeys an exact multiplicative recursion."
kind: theorem
rigor: proved
assumes: ["[[Balanced linear paths with positive initial factors]]", "[[Training examples linked by pairs of input coordinates]]", "[[Only the first training residual is initially nonzero]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
uses: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Take [[Balanced linear paths with positive initial factors]], [[Training examples linked by pairs of input coordinates]] and [[Only the first training residual is initially nonzero]]. Use [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the [[Squared loss|squared errors]]. The parameters converge and the [[Infinite training time|limiting predictor]] interpolates.

For each coordinate $j=(i,\pm)$ write

$$a=L-2,\qquad\gamma=L/a,\qquad
P_j(v)=\frac1M\sum_{k=1}^M z_{jk}^L(1-av z_{jk}^a)^{-\gamma}.$$

Define $\zeta_i$ to be the integrated residual $\int_0^t (y_i-f_s(x_i))\,\mathrm{d}s$, with $\zeta_{n+1}=0$. The two coefficients in pair $i$ are

$$A_{i,\pm}(t)=P_{i,\pm}(v_{i,\pm}(t)),\qquad v_{i,\pm}=\zeta_i\pm\psi\zeta_{i+1}.$$

Let $\nu_i$ be the first **positive** order of a nonzero derivative of $\zeta_i$ at zero. Let $h_i$ be the first **positive** order at which the two response functions $P_{i,+},P_{i,-}$ have unequal derivatives at zero. Give either index value infinity if the set is empty. Then

$$\boxed{\qquad\nu_1=1,\qquad \nu_{i+1}=1+h_i\nu_i\quad(1\le i<n).\qquad}$$

All factors are positive orders, so an infinite factor gives infinity. Both $v_{i,+}$ and $v_{i,-}$ have first nonzero order $\nu_i$.

For the [[Derivative order for predicting an unseen output|derivative observations]] through order $q$, two matched runs necessarily have matching path moments within every corresponding group $j=(i,\pm)$ at powers

$$L+ak,\qquad 0\le k\le \lfloor q/\nu_i\rfloor.$$

Use zero for the quotient by infinity. When $\nu_i>q$, only the order-zero moment is asserted.

> [!notation]
> - $a$, $\gamma$, $P_j$, $v$ — depth minus two, pole exponent, coefficient response and scalar argument, with $v_{i,\pm}$ the arguments for pair $i$.
> - $\zeta$, $\nu_i$, $h_i$, $q$, $s$ — integrated residual vector, order at which its entry $i$ starts, first unequal positive response order in pair $i$, observed derivative order and integration time.

## Proof

**Response equations.** Symmetry keeps the factors of each path equal. As in [[The derivative order for balanced linear paths on a fixed design matrix]], the factor starting at $z$ equals $z(1-avz^a)^{-1/a}$ at argument $v$ given by the corresponding entry of $X^\top\zeta$. Indeed its derivative in that argument is its $(L-1)$-st power. This gives the asserted $P_j$. The convergence argument there applies for each fixed instance. The vector with entries $y_i/2$ on pair $i$ is strictly positive and feasible. Each finite collection of initial path values has a positive minimum. The potential obtained by integrating each $P_j$ minus its feasible coefficient is strictly convex in $\zeta$ with compact sublevel sets inside the pole constraints, as $X$ has full row rank. The proof of convergence uses no initial correlation condition. Every terminal argument is strictly below its first pole.

Set $G_j(v)=P_j(v)-P_j(0)$. For $1\le i<n$, the vanishing initial residual after the first example gives

$$\dot\zeta_{i+1}=
\psi\big(G_{i,-}(v_{i,-})-G_{i,+}(v_{i,+})\big)
-G_{i+1,+}(v_{i+1,+})-G_{i+1,-}(v_{i+1,-}).$$

**First nonzero orders.** Since $\dot\zeta_1(0)\ne0$, $\nu_1=1$. Suppose that the derivatives through order $k$ of all entries after $i$ vanish at zero. This holds at $k=0$. In the displayed equation, the order-$k$ Taylor coefficient of the right side equals that of

$$\psi\big(G_{i,-}(\zeta_i)-G_{i,+}(\zeta_i)\big).$$

All later equations have zero right-side coefficients at this order. The first possible nonzero order of this difference is $h_i\nu_i$. When finite, its coefficient is the nonzero leading coefficient of the response difference times $\psi$ times the leading coefficient of $\zeta_i$ raised to $h_i$. Thus induction on $k$ gives vanishing through $h_i\nu_i$ for all entries after $i$, followed by a nonzero derivative at the next order for $\zeta_{i+1}$ if finite. This also proves the assertion for infinite orders by considering every finite $k$. In particular $\zeta_{i+1}$ cannot cancel a finite leading term of $\zeta_i$ in $v_{i,\pm}$.

**Observation.** Matching functions through order $q$ on all inputs matches every coefficient through that order. Hence $\zeta$ and all $v_{i,\pm}$ match through order $q+1$ by the residual equations. For an argument of finite leading order $\nu_i\le q$, recover the Taylor coefficients of $P_j$ successively. After subtracting terms below power $k$, the coefficient of time order $k\nu_i$ is the coefficient of power $k$ times a known nonzero number, the $k$-th power of the leading argument coefficient. The identity

$$P_j^{(k)}(0)=\left(\prod_{k'=0}^{k-1}(L+k'a)\right)
\frac1M\sum_{k'=1}^M z_{jk'}^{L+ak}$$

from differentiating the response yields the stated moments. The constant term always follows directly. ∎

> [!notation]
> - $G_j$ — increment of a response from its initial value.

## Remarks

The positive response orders multiply as one moves along the rows, with one extra integration per row. For example, if each pair before the last has equal first response derivatives and different second ones, $\nu_i=2^i-1$. This is an order of vanishing at the start of training. The duration in training time is a different quantity.
