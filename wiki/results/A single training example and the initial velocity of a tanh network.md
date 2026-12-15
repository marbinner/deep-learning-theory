---
type: result
summary: "For a fully connected bias-free tanh network with zero readout and one training example, the full initial velocity determines the trained predictor, including with repeated hidden weights."
kind: theorem
rigor: proved
assumes: ["[[A fully connected tanh network with zero output weights]]", "[[One training direction and an orthogonal test direction]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Two-layer network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Consider [[A fully connected tanh network with zero output weights]] and [[One training direction and an orthogonal test direction]]. Apply [[Gradient flow (definition)|gradient flow]] to half the [[Squared loss|squared error]]. The initial function is identically zero. Its initial time derivative is

$$F(U,x)=\frac{1}{m^2}\sum_{j=1}^m
\tanh(u_j^{(1)})\tanh(u_j^\top x).$$

Knowing this velocity function on every input determines the multiset of initial hidden weights, including multiplicities. Thus it determines the entire trajectory of output functions. The parameters converge and interpolate at [[Infinite training time|infinite time]]. The limiting test answer $G(U)=f_\infty(e_2)$ is real analytic on the admissible set.

In particular the [[Derivative order for predicting an unseen output]] on this test is one for every fixed $0<\varepsilon\le1/2$.

> [!notation]
> - $F$, $G$, $\varepsilon$ — initial output velocity, limiting test answer and tolerance.

## Proof

**Time evolution.** Write $v_j=w_j^{(1)}$ and let $\tau$ start at zero with $\dot\tau=(1-f_t(e_1))/m$. Only the first hidden coordinate and each output weight can move. By the chain rule they solve the following system composed with $\tau$,

$$\frac{\mathrm{d}a_j}{\mathrm{d}\tau}=\tanh(v_j),\qquad
\frac{\mathrm{d}v_j}{\mathrm{d}\tau}=a_j(1-\tanh^2(v_j)).$$

The initial output weights vanish. Taking a time derivative at zero gives the asserted $F$. As functions of $\tau\ge0$, $a_j$ increase from zero and $v_j$ stay at least their positive initial values. The system is global since the first derivatives of the readouts are bounded by one and the hidden derivatives by the readouts. The training prediction

$$Y(\tau)=\frac1m\sum_j a_j(\tau)\tanh(v_j(\tau))$$

starts at zero and has derivative at least $\sum_j\tanh^2(u_j^{(1)})/m>0$. Thus $Y(\tau_\star)=1$ has a unique positive solution. The scalar equation $\dot\tau=(1-Y(\tau))/m$ converges monotonically to it by uniqueness and the sign of the derivative below the root. The parameters converge and

$$G(U)=\frac1m\sum_j a_j(\tau_\star)\tanh(u_j^{(2)}).$$

To see analyticity directly put $c_j=\sinh(u_j^{(1)})$. One may write

$$a_j=c_j\sinh(q_j),\qquad \sinh(v_j)=c_j\cosh(q_j),\qquad
\tau=\int_0^{q_j}\sqrt{1+c_j^2\cosh^2(\xi)}\,\mathrm{d}\xi.$$

Differentiation verifies the equations and initial values. The last function of $(q_j,c_j)$ is real analytic by rescaling the integral to a compact unit interval and locally expanding the square root about a strictly positive argument, uniformly there. Its derivative in $q_j$ is positive. The analytic implicit function theorem applied here and then to $Y(\tau_\star)=1$ proves the assertion about $G$. These formulas also give continuity if some first coordinates go to zero with at least one still positive.

> [!notation]
> - $v_j$, $\tau$, $\tau_\star$, $Y$ — first hidden coordinate, rescaled integrated residual, its terminal value and training prediction in that variable.
> - $c_j$, $q_j$, $\xi$ — initial hyperbolic sine, auxiliary scalar for each unit and integration variable.

**Identifying the initial weights.** Take the finite union of distinct initial vectors of two starts. They have positive first coordinate, so one can choose a direction close to $e_1$ in which their projections are positive and pairwise distinct, avoiding finitely many hyperplanes. Restrict $F$ to this line. For distinct positive slopes $\alpha_i$, the functions $\tanh(\alpha_i v)$ of a real variable $v$ are linearly independent. Indeed any vanishing linear combination has coefficients summing to zero by taking $v$ to infinity. Subtract the constants and multiply by $\exp(2\alpha_{\min}v)$, where $\alpha_{\min}$ is the smallest slope. Only the term at that slope survives in the limit, with multiplier $-2$. Its coefficient must vanish, and induction eliminates the rest.

Therefore each weight has the same coefficient on the two sides. Dividing by its strictly positive factor $\tanh(u_j^{(1)})/m^2$ recovers its count. A permutation has no effect on the flow. This proves the upper bound of one. For the lower bound take every hidden vector equal to $e_1$ in one start and to $e_1+e_2$ in the other. Then $G$ is zero in the first and at least $\tanh(1)>1/2$ in the second by interpolation, though the initial functions coincide. ∎

> [!notation]
> - $\alpha_i$ — positive projection of a distinct hidden vector onto the chosen direction.

## Remarks

The zero initial output contains no information about the hidden weights. The velocity contains a whole function of the input. How many scalar evaluations are needed to recover its predictive information is a separate question.
