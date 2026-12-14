---
type: result
summary: "With independent first success times and pass-fail feedback, reallocating a fixed budget can at most double the expected number of problems solved. For independent draws with replacement the sharp factor drops to about 1.58."
rigor: proved
kind: proposition
assumes: ["[[Independent times to a first correct answer]]", "[[Pass-fail problems]]"]
architectures: ["[[Transformers]]"]
independent-of: [initialization, objective, regime]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Test-time compute scaling]]", "[[Allocation of inference compute across problems]]"]
review: draft
---

A transformer has a fixed budget to solve several problems. How much can it gain by reallocating attempts after seeing which problems are solved?

Assume [[Independent times to a first correct answer|independent times to a first correct answer]]. A **fixed allocation** assigns each problem an attempt count before observing any outcomes. It cannot transfer unused attempts. An **adaptive allocation** can give each next attempt to any unsolved problem based on earlier checks. Both have the same total budget on every run.

**The best adaptive allocation solves at most twice as many problems in expectation as the best fixed allocation.** No smaller constant works for all such solvers. If every attempt on each problem is an independent draw with the same success probability for that problem, the sharp factor is smaller, $\mathrm{e}/(\mathrm{e}-1)\approx 1.58$.

For a family approaching the bound, let each problem have one correct candidate among $2r-1$ candidates in independent uniform random order, for an integer $r\geq2$. Give the allocator $N=rM$ attempts. The optimal fixed allocation solves an expected fraction $r/(2r-1)$. Solving problems one at a time and moving on immediately after each success solves an expected fraction at least

$$1-\frac{1}{M}-\sqrt{\frac{1-1/r^2}{12M}}.$$

> [!notation]
> - $r$ — mean number of attempts to solve one problem in the uniform example.

```figure
id: adaptive-allocation-gap
title: The benefit of moving on after a success
about: Each problem contains one correct answer in a random ordering. The budget is the number of problems times the mean search time. The upper curve is a lower bound on the fraction solved by working through problems in order. The lower curve is the exact optimum when attempt counts are fixed in advance.
x: number of problems | 10 .. 500
y: expected fraction solved | 0.45 .. 1.02
control: mean | mean attempts per problem | 2, 5, 10, 50, 100 | 10
series: sequential lower bound | 1-1/x-sqrt((1-1/mean^2)/(12*x))
series: fixed optimum | mean/(2*mean-1)
```

## Proof

**An allocation fixed by a separate run.** Simulate any adaptive policy using independent copies of the first success times. Record how many attempts it gives each problem. Use those counts as a fixed allocation on a fresh run. Their sum is at most $N$.

Fix problem $i$. Freeze the simulated times of the other problems and the policy's random choices. Let $C_i$ be the number of attempts that problem $i$ would receive if it always failed. Extend the policy arbitrarily on any impossible histories while respecting the budget. This cap is independent of both its simulated time $T_i$ and its fresh time $T'_i$. Until the first success the policy sees exactly the same history as on the always-failing path. Its actual count is therefore $\min(T_i,C_i)$.

The fresh run solves this problem if $T'_i\leq\min(T_i,C_i)$. By symmetry between the two independent times,

$$\mathbb{P}\big(T'_i\leq\min(T_i,C_i)\big)
\geq \frac12\mathbb{P}\big(\min(T_i,T'_i)\leq C_i\big)
\geq \frac12\mathbb{P}(T_i\leq C_i).$$

Indeed, on the middle event at least one of the two times is earliest and within the cap. Here $\mathbb{P}(T_i\leq C_i)$ is the adaptive policy's chance of solving the problem. Sum over problems. Some deterministic allocation of the recorded counts does at least as well as their average. The simulation is an existence argument and consumes no attempts in that fixed allocation.

**A family approaching two.** For a fixed count $k$, a problem in the example is solved with probability $\min(k/(2r-1),1)$. Summing gives at most $rM/(2r-1)$ solutions, attained by assigning exactly $r$ attempts to each problem.

Now process the problems in order. Write $U=\sum_i T_i$ for the attempts required to solve them all, and let $J_i$ indicate that problem $i$ is started before the budget runs out. Whether it starts depends only on earlier times, so $\mathbb{E}[J_i T_i]=r\mathbb{E}J_i$. The total work required by the started problems is at least the work actually spent, hence

$$r\mathbb{E}\sum_i J_i=\mathbb{E}\sum_i J_i T_i\geq
\mathbb{E}\min(U,rM)=rM-\tfrac12\mathbb{E}|U-rM|.$$

The last equality uses $\mathbb{E}U=rM$. Summing the squares of the integers from $1$ to $2r-1$ gives $\operatorname{Var}(T_i)=(r^2-1)/3$. By independence and Cauchy–Schwarz, $\mathbb{E}|U-rM|\leq\sqrt{M(r^2-1)/3}$. At most one started problem remains unfinished. Subtract one from the bound on expected starts and divide by $M$ to obtain the claimed fraction.

As $M$ grows the sequential fraction tends to one. The ratio to the fixed optimum tends to $(2r-1)/r$, which approaches two as $r$ grows.

> [!notation]
> - $C_i$ — attempts assigned to problem $i$ on the path where it always fails.
> - $T'_i$ — independent copy of the first success time.
> - $U$ — total work needed to solve every problem.
> - $J_i$ — indicator that the sequential policy starts problem $i$.

**Independent repeated attempts.** Now suppose that each new attempt on problem $i$ succeeds independently with probability $q_i$. Let $a_i$ be the adaptive policy's expected number of attempts on that problem. Its probability of solving the problem is $u_i=q_i a_i$ because each attempt is chosen before observing its outcome and the policy stops trying a problem on success.

Construct a random fixed allocation by assigning each of the $N$ slots independently to problem $i$ with probability $a_i/N$. Leave any remaining probability for an idle slot. This is possible since $\sum_i a_i\leq N$. On fresh draws the probability of solving problem $i$ is

$$1-(1-u_i/N)^N\geq 1-\exp(-u_i)\geq (1-\mathrm{e}^{-1})u_i.$$

The first inequality uses the tangent bound on the exponential at zero. The second uses concavity on $[0,1]$. Sum and take a deterministic allocation at least as good as the average.

For sharpness set every $q_i=1/r$ and $N=rM$. The best fixed allocation gives exactly $r$ draws to each problem since each additional draw contributes less than the preceding one. Its expected solved fraction is $1-(1-1/r)^r$. An adaptive policy that always attempts an unsolved problem solves $\min(Z,M)$ problems in distribution, where $Z$ is the number of successes in $rM$ independent trials with probability $1/r$. Indeed, the trials may continue on paper after the final problem is solved. Since $\mathbb{E}Z=M$ and $\operatorname{Var}(Z)=M(1-1/r)$, the expected shortfall from $M$ is at most $\mathbb{E}|Z-M|\leq\sqrt{M}$. First let $M$ grow and then let $r$ grow. The ratio tends to $\mathrm{e}/(\mathrm{e}-1)$.

> [!notation]
> - $q_i$ — success probability per independent attempt on problem $i$.
> - $a_i$ — expected number of attempts assigned to problem $i$.
> - $u_i$ — adaptive probability of solving problem $i$.
> - $Z$ — total successes when the hypothetical trials continue for the full budget.

## Remarks

This bounds the gain from reallocating a common budget across problems. The [[Test-time compute allocation|choice of search method within a problem]] is held fixed. The two constants separate search without replacement from repeated independent draws. Neither accounts for information about one problem gained while solving another.
