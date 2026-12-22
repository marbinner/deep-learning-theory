---
type: result
summary: "If the weights of the directions of a target fall as a power above one half of the rank, the risk of a two-layer network under online SGD is within constants of a power of the number of steps plus a power of the width."
rigor: proved
kind: proposition
provenance: published
source: "[[ren2025emergence]]"
locator: "Proposition 2.2, Section 2.3; Appendix E"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Even function of information exponent above two summed over orthonormal directions with weights]]", "[[Direction weights that fall as a power of the rank with an exponent above one half]]", "[[Two-homogeneous sum of units that share the function of the target]]", "[[Weight vectors uniform on a sphere whose radius is a large negative power of the dimension]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Dimension above a high power of the number of directions and a width above the number to be learned]]"]
uses: ["[[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights]]"]
shows: ["[[Neural scaling laws]]"]
explains: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]", "[[Theory of neural scaling laws]]", "[[Learning order from the data distribution]]"]
review: draft
---

Take the setting of [[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights]], with weights $a_k^\star = k^{-\gamma}/Z$ for an exponent $\gamma > 1/2$ ([[Direction weights that fall as a power of the rank with an exponent above one half]]). Then, with high probability:

- Each of the first $P_1$ directions is learned, where $P_1$ is of order $m$ up to logarithms. Direction $k$ is learned after $k^{\gamma} d^{\kappa/2 - 1}/\eta$ steps, up to logarithms.
- There is a time $T_{\min}$ of order $d^{\kappa/2 - 1}/\eta$, up to logarithms of the width, such that the risk satisfies

$$\mathbb{E}\,(f_t(x) - f^\star(x))^2 \asymp \left(\frac{t}{T_{\min}}\right)^{-\frac{2\gamma - 1}{\gamma}} + \left(\frac{m}{\log m}\right)^{-(2\gamma - 1)}$$

up to an additive error of order $\varepsilon$, **for every number of steps $t$ from $T_{\min}$ to a small constant times $P^{\gamma}\, T_{\min}$**. The constants depend on $\gamma$.

The first term is what training has not learned yet. The second is what a network of this width cannot learn. The range of times runs from the first direction to the last, so it grows with the number of directions.

```quote
our scaling law in Proposition 2.2 consists of the approximation bottleneck $\tilde{\Theta}(m^{1-2\beta})$, governed by the width of the student network, and the optimization bottleneck $\Theta\big((\eta td^{1-I})^{(1-2\beta)/\beta}\big)$, governed by the number of online SGD steps (or equivalently number of samples).
```

```figure
id: online-sgd-power-law-risk
title: Risk against the number of steps for a target whose direction weights fall as a power of the rank
about: The idealized curve behind the proposition: direction k is learned at the time k^γ, in units of the time of the first one, if k is at most the number of directions that the width can hold. The risk is the sum of the squared weights k^(−2γ) of the missing directions over the sum for all 300 directions. The random spread of the learning times is left out. The grey line is the power law t^(−(2γ − 1)/γ) of the proposition, drawn with the constant one. Drawn for times from 1 to 10,000.
x: number of steps, in units of the time of the first direction | 1 .. 10000 | log
y: risk | 0.002 .. 1 | log
control: g | exponent of the direction weights *γ* | 0.6 .. 2 step 0.1 | 1
control: w | directions that the width can hold | 10, 30, 100 | 30
let: z = sum(k, 1, 300, k^(-2*g))
series: risk | 1 - sum(k, 1, w, k^(-2*g) * (k^g <= x)) / z
series: power law | x^(-(2*g - 1)/g) | grey
```

> [!notation]
> - $P$ — the number of directions of the target.
> - $\kappa$ — the information exponent of the function that is applied to each direction, an even number of at least four.
> - $T_{\min}$ — the time from which the power law holds: the order of the time at which the first direction is learned.

## Proof

In the source, Appendix E. By the theorem on the single directions the risk at time $t$ is the sum of $(a_k^\star)^2$ over the directions that are missing. Two things have to be shown. The units pick up all directions of large weight, so none of the first ones is left out. And the largest overlaps at the start all have about the same size, so the order of the learning times is that of the weights. At time $t$ the directions up to rank about $(t/T_{\min})^{1/\gamma}$ have been learned, and the sum of $k^{-2\gamma}$ over the later ones gives the exponent.

## Remarks

- **Where the power law comes from.** Every single direction is learned in a sudden drop. The smooth curve is the sum of many drops, and its exponent is set by the weights of the target alone.
- **Steps and examples** are the same here, since every step uses a fresh example. The learning rate is fixed along the run, and it has to be small enough for the smallest weight that is to be learned. A learning rate chosen from the number of examples gives another exponent: [[With a learning rate set by the sample size, the risk of online SGD on a power-law sum falls as a power of the samples]].
- **Best width for a budget.** If the cost is the width times the number of steps, the sum of the two terms is smallest for a width that grows as the power $1/(1 + \gamma)$ of the cost, and the risk then falls as the power $(2\gamma - 1)/(1 + \gamma)$ of it (Section 2.4).
- **Weights that fall more slowly.** For $\gamma < 1/2$ the source says in a remark that the curve is one minus a power of time and not a decaying power law.
- **Narrow networks.** The theorem that the proof uses ends when the last of the $P_1$ directions is learned. For a width far below $P$ the range of times in the proposition is longer than that, and the source does not discuss the difference.
- The source gives the power of the logarithm in $T_{\min}$ as `2I - 2`. The learning times of its theorem, with squared overlaps of order $(\log m)/d$ at the start, give half of this power. The exponents of the law do not depend on it.
- **In simulations** with gradient descent on the exact risk, $d = 2048$, $P = 1024$ and $\gamma = 0.8$, the curves become smooth and end on a floor for each width. The smallest risk over all widths falls with the cost a little faster than predicted, which the source puts down to cutting off an infinite power-law sum (Section 2.4, Figure 2).
