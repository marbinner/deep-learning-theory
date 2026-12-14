---
type: result
summary: "In a two-layer quadratic network, the number of exact initial time derivatives needed to bound the final prediction gap grows logarithmically with width. Matching the largest initial output weight gives a bound independent of width."
rigor: proved
kind: theorem
models: ["[[Two-layer network]]"]
assumes: ["[[Aligned quadratic units with a free output weight]]", "[[One training input and an orthogonal probe]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Two-layer network]]", "[[Neural tangent kernel]]", "[[Predicting the learned function from early training]]"]
review: draft
---

Two networks can start with identical functions and [[Neural tangent kernel (definition)|neural tangent kernels]] on **all** inputs and still give different answers after fitting the same example. How many more derivatives of the function would suffice?

Take [[Aligned quadratic units with a free output weight|aligned quadratic units]] and [[One training input and an orthogonal probe|one example]] $(e_1,2)$. Train all weights by [[Gradient flow (definition)|gradient flow]] on half the squared error, with time scaled by $m$. Take the training limit at each width before varying the width.

Compare two networks of width $m$. Require that the initial function and its first $q$ time derivatives agree **as functions of the input**. Let $D(m,q)$ be the supremum of their absolute final prediction gap at $e_2$. For each fixed $0<\varepsilon<1/80$ the least $q$ with $D(m,q)\leq\varepsilon$ is bounded above and below by positive multiples of $\log m$ for all sufficiently large $m$.

If the largest initial output weights agree too, a number of derivatives depending only on $\varepsilon$ suffices at every width.

> [!notation]
> - $q$ — number of time derivatives matched in addition to the initial function.
> - $D(m,q)$ — worst final disagreement under that matching condition.
> - $\varepsilon$ — tolerance for the prediction gap.

**An example at width 385.** The two rows give multiplicities of the initial output weights. The first four moments match, hence so do the initial function, its first time derivative and the tangent kernel. Both training predictions tend to two. The final predictions on the probe are approximately $0.708$ and $0.410$, respectively.

| Network | 4/32 | 5/32 | 6/32 | 7/32 | 8/32 | 12/32 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 35 | 0 | 280 | 0 | 70 | 0 |
| B | 0 | 160 | 0 | 224 | 0 | 1 |

```figure
id: matched-initial-derivatives
title: Two predictions at the same training error
about: Each curve solves the scalar equation in the proof for the training prediction on the horizontal axis, then evaluates the first moment at that point. The two networks start together. In B a single large unit grows fast enough to fit most of the training signal, leaving the other units less time to grow.
x: training prediction | 0.015625 .. 2
y: prediction on the orthogonal probe | 0.15 .. 0.75
let: left = root(t,0,1.9,35*(4/(32-8*t))^3+280*(6/(32-12*t))^3+70*(8/(32-16*t))^3-385*x/2)
let: right = root(t,0,1.32,160*(5/(32-10*t))^3+224*(7/(32-14*t))^3+(12/(32-24*t))^3-385*x/2)
series: A | (35*4/(32-8*left)+280*6/(32-12*left)+70*8/(32-16*left))/385
series: B | (160*5/(32-10*right)+224*7/(32-14*right)+12/(32-24*right))/385
```

## Proof

**Solving the training dynamics.** Put $r=2-f_t(e_1)$. Differentiating gives

$$\dot a_j=r u_j^2,\qquad \dot u_j=2r a_j u_j,\qquad \dot v_j=0.$$

Thus $u_j=\sqrt{2}a_j$ and $v_j=1$ throughout. With $\dot s=r$ and $s(0)=0$, define

$$g_s(z)=\frac{z}{1-2sz},\qquad M_k(s)=\frac1m\sum_j g_s(z_j)^k.$$

Then $a_j=g_s(z_j)$ and

$$f_t(x)=2M_3\,(x^{(1)})^2+2\sqrt{2}M_2 x^{(1)}x^{(2)}+M_1\,(x^{(2)})^2,\qquad \dot s=2-2M_3(s).$$

The moments in this expression are evaluated at $s(t)$. The third moment starts below one and increases strictly to infinity as the first pole is approached. Thus $s(t)$ tends to the unique root of $M_3(s)=1$ before that pole. The final probe prediction is $M_1$ there. In the table, the roots lie in $(1.70622,1.70624)$ and $(1.26278,1.26280)$ by direct substitution. Evaluating $M_1$ at the endpoints gives the stated rounding.

**Which data match?** The initial function gives the first three moments. Since

$$\frac{\mathrm{d}}{\mathrm{d}t}M_k(s(t))=2kr M_{k+1}(s(t)),$$

each derivative uses at most one further moment. Conversely, the derivative of order $j$ of the third moment at time zero contains $M_{3+j}(0)$ with coefficient $\prod_{k=3}^{j+2}2k r(0)>0$. All other terms involve lower moments by induction. Hence matching through order $q$ is equivalent to matching moments through $h=q+3$. Each parameter derivative of the output at initialization is at most quadratic in that unit's $z_j$. The inner product defining the tangent kernel therefore uses moments only through four.

> [!notation]
> - $r$ — target minus training prediction.
> - $s$ — integrated residual, with terminal values $s_1$ and $s_2$ for the two networks.
> - $g_s$ — output weight reached from an initial value $z$.
> - $z$ — possible initial output weight.
> - $M_k$ — moment of order $k$ of the output weights.
> - $h$ — highest matched moment order.

**A pair for every order.** Place ordinary weights at $z_j=(h+j)/(8h)$ for grid indices $0\leq j\leq h$ and one exceptional weight at $z_{2h}=3/8$. Here the indices enumerate grid points. For every polynomial $P$ of degree at most $h$,

$$\sum_{j=0}^h c_j P(z_j)=P(3/8),\qquad
c_j=(-1)^{h-j}\binom{2h}{j}\binom{2h-j-1}{h-j}.$$

Indeed, these are the Lagrange interpolation coefficients obtained by multiplying $(2h-k)/(j-k)$ over ordinary indices $k\ne j$. Give A the positive multiplicities and B the absolute negative multiplicities plus one copy of $3/8$. Taking $P=1$ gives equal widths. Increasing the upper index of the second binomial by one bounds $|c_j|$ by $\binom{2h}{h}\binom{h}{j}$. Thus the common width is at most $8^h$. Pad both networks with identical copies of $1/4$ to reach any larger width.

A stops at $s_1\geq3/2$ because all its weights start at or below $1/4$. B stops at $s_2<4/3$ because of its exceptional unit. On $[1/8,1/4]$ the difference $g_{3/2}-g_{4/3}$ is increasing and starts at $1/80$. On the same interval the geometric expansion gives

$$P_h(z)=z\sum_{j=0}^{h-1}(8z/3)^j,\qquad
0\leq g_{4/3}(z)-P_h(z)\leq \tfrac34(2/3)^h.$$

A's final mean exceeds its polynomial average by at least $1/80$. The polynomial averages match, and $P_h$ is nonnegative at the exceptional point. That unit contributes at most $m^{-2/3}$ to B's mean because the final third moment is one. Consequently

$$D(m,h-3)\geq 1/80-\tfrac34(2/3)^h-m^{-2/3},\qquad m\geq8^h.$$

Taking $h=\lfloor\log(m)/\log(8)\rfloor$ proves the lower bound.

> [!notation]
> - $P$ — polynomial on the initial weights, with $P_h$ the displayed truncation.
> - $c_j$ — signed multiplicity at grid point $j$.

**Why logarithmic order suffices.** Take any matched pair. Relabel the networks A and B in decreasing order of their terminal values $s_1\geq s_2$. Let $Z_1,Z_2$ be the respective maxima at initialization. Matching the moment of order $h$ gives $Z_2^h\leq m Z_1^h$.

Fix $0<\delta<1$ and suppose $s_1-s_2\geq\delta$. Since $2s_1 Z_1<1$ and $Z_1\geq1/8$, for $h\geq (16/\delta)\log m$ we have

$$2s_2\max(Z_1,Z_2)\leq m^{1/h}(1-\delta/4)\leq\exp(-3\delta/16).$$

At $s_2$ truncate $g_{s_2}(z)^3=z^3\sum_{j\geq0}\binom{j+2}{2}(2s_2z)^j$ at degree $h$. The polynomial averages match. The remaining tails tend uniformly to zero since a geometric series times a quadratic in the index converges. Yet the third moments differ by at least $6\delta/8^4$ because B has reached one and A still has at least $\delta$ to go with $\mathrm{d}M_3/\mathrm{d}s=6M_4\geq6/8^4$. This is impossible once $h$ exceeds a constant depending only on $\delta$. With equal maxima the factor $m^{1/h}$ can be omitted and so can the logarithmic restriction.

At $s_2$ both second moments are at most one by the third-moment bound. Put $\xi=2s_2z$. The degree-$h$ truncation of $g_{s_2}$ has remainder

$$0\leq g_{s_2}(z)\xi^h\leq\frac{g_{s_2}(z)}{(h+1)(1-\xi)}
\leq\frac{8g_{s_2}(z)^2}{h+1},$$

using $(h+1)\xi^h\leq\sum_{j=0}^h \xi^j$. Thus the first moments differ by at most $8/(h+1)$ at $s_2$. A then moves for less than $\delta$ with $\mathrm{d}M_1/\mathrm{d}s=2M_2\leq2$. Take $\delta=\varepsilon/4$ and $h$ large enough that $8/(h+1)\leq\varepsilon/2$.

> [!notation]
> - $Z$ — largest initial output weight, written $Z_1$ for A and $Z_2$ for B.
> - $\delta$ — proposed gap in terminal integrated residuals.
> - $\xi$ — ratio in the geometric series at the earlier terminal value.

## Remarks

The bound concerns exact derivatives on every input. Recovering high moments from noisy observations can be ill-conditioned. The construction uses a restricted initialization and one example. It gives a difference between learned functions without assuming either answer is correct.
