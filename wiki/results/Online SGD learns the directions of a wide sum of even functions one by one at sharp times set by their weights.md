---
type: result
summary: "Online SGD on a wide two-layer network learns each direction of a sum of even functions almost at once, after a time inverse to the weight of the direction and to a power of the overlap at the start."
rigor: proved
kind: theorem
provenance: published
source: "[[ren2025emergence]]"
locator: "Theorem 2.1, Section 2.2; Appendix D"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Even function of information exponent above two summed over orthonormal directions with weights]]", "[[Two-homogeneous sum of units that share the function of the target]]", "[[Weight vectors uniform on a sphere whose radius is a large negative power of the dimension]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Dimension above a high power of the number of directions and a width above the number to be learned]]"]
uses: ["[[Information exponent (definition)]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
quantity: ["[[Population risk]]"]
about: ["[[Learning order from the data distribution]]", "[[Online learning dynamics in teacher-student models]]", "[[Effective dynamics of summary statistics]]"]
review: draft
---

Take [[Isotropic Gaussian covariates|isotropic Gaussian inputs]] and a target that is an [[Even function of information exponent above two summed over orthonormal directions with weights|even function $\varphi$ of information exponent $\kappa \ge 4$, summed over $P$ orthonormal directions with weights $a_k^\star$]]. Train a [[Two-homogeneous sum of units that share the function of the target|network of $m$ units with the same function]] by [[One-pass SGD|SGD with one fresh example at each step]] on half the squared error, from [[Weight vectors uniform on a sphere whose radius is a large negative power of the dimension|very short, random weight vectors]]. Fix the number $P_1 \le P$ of directions to be learned. The sizes satisfy [[Dimension above a high power of the number of directions and a width above the number to be learned]], and the learning rate is at most

$$\eta \lesssim \frac{a_{\min}\, \delta}{\bigl(\sum_k a_k^\star\bigr)^2\, m P\, \operatorname{polylog}(md/\delta)}\, \min\bigl(\Delta^2 d^{-\kappa/2},\, \varepsilon^2\bigr).$$

Then, with probability at least $1 - \delta$, there are $P_1$ units, each matched with a direction of its own. Let unit $j$ be matched with direction $q_j$, and let $s_j$ be the cosine of the angle between the two at the start. Define

$$T_j = \frac{1}{\kappa(\kappa - 2)\, \hat\varphi_\kappa^2\; \eta\, a_{q_j}^\star\, \lvert s_j \rvert^{\kappa - 2}}$$

in numbers of steps. **For all steps $t \le (1 + \Delta/4) \max_j T_j$:**

- Until $(1 - \Delta/256)\, T_j$ the squared cosine between unit $j$ and its direction is at most $d^{-1/2}$, and the unit is still very short.
- From $(1 + \Delta/4)\, T_j$ on, the squared cosine is at least $1 - \varepsilon$, and the squared length of the unit equals $a_{q_j}^\star$ up to a small error.
- The units without a direction stay very short.
- Write $f_t$ for the network after $t$ steps. Outside the short windows around the times $T_j$, the risk is the sum of the squared weights that are missing:
$$\mathbb{E}\,(f_t(x) - f^\star(x))^2 = 1 - \sum_{j \,:\, T_j \le t} \bigl(a_{q_j}^\star\bigr)^2 + O(\varepsilon).$$

The start is random, so $s_j^2$ is of order $1/d$ up to logarithms, and $T_j$ is of order $d^{\kappa/2 - 1} / (\eta\, a_{q_j}^\star)$. With the largest learning rate that the theorem allows, all $P$ directions are learned to an error of $1/d$ within $d^{\kappa - 1}$ steps times a power of $P$, up to logarithms, if the smallest weight is at least a negative power of $P$. This is also the number of examples. The theorem covers the whole of training from the random start until the last of the $P_1$ directions is learned.

```quote
(Convergence). $\bar{v}_{p,\pi(p)}^{2}(t)\geq 1-\varepsilon_{D}$ and $\left\|{\bm{v}}_{p}(t)\right\|^{2}=a_{\pi(p)}\pm\varepsilon_{R}$ for all $p\in[P_{*}]$, $(1+\Delta/4)T_{p}\leq t\leq T_{\max}$. [...] (Sharp Transition). $\bar{v}_{p,\pi(p)}^{2}(t)\leq d^{-1/2}$ and $\left\|{\bm{v}}_{p}(t)\right\|^{2}\leq\sigma_{1}^{2}$ for all $p\in[P_{*}]$, $t\leq(1-\Delta/256)T_{p}$.
```

> [!notation]
> - $q_j$ — the number of the direction that unit $j$ learns.
> - $s_j$ — the cosine of the angle between unit $j$ and its direction at the start.
> - $T_j$ — the step at which unit $j$ learns its direction.
> - $\varepsilon$ — the accuracy to which a direction is learned. It is smaller than $1/d$, and at least of the order of $d^{-(\kappa/2 - 1/4)} \sum_k a_k^\star / a_{\min}$.
> - $\operatorname{polylog}$ — a power of the logarithm of its argument.
> - $P$ — the number of directions of the target.
> - $\kappa$ — the information exponent of $\varphi$, an even number of at least four.

## Proof

In the source, Section 3 and Appendices B to D. While all units are short, the cosine between a unit and one direction follows the equation of a target with that direction alone. Its solution stays small and then explodes at the time $T_j$. The unit grows fast only after it has turned, up to the squared length at which it cancels that part of the target. The direction then no longer pulls the other units. The matching is greedy: the pair with the largest product of the weight and of the power $\kappa - 2$ of the cosine is formed first, its unit and its direction are taken out, and so on. Appendix C proves the same for gradient flow on the risk. Appendix D bounds the noise of the single examples along the way.

## Remarks

- **What is new against earlier limits.** The number of directions grows with the dimension, and the theorem follows training from a random start until all directions are learned. The limits for [[Closed summary statistics of online SGD converge to a stochastic differential equation|a fixed number of overlaps]] hold for a fixed number of overlaps and for a time of order one.
- **The cost in the dimension** is that of one direction: $d^{\kappa - 1}$ is also the threshold of [[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]], up to logarithms.
- The learning rate depends on the smallest weight that is to be learned, and on the width.
- The risk is written here without the factor one half of the loss. The source prints it this way too, and leaves out the factor in the statement.
- The source writes the information exponent as `2I`, the number of learned directions as `P_*`, the cosine as `\bar v_{p,\pi(p)}` and the accuracy as `\varepsilon_D`.
