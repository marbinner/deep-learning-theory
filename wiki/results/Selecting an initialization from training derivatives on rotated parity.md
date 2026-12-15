---
type: result
summary: "For a fixed finite list of starts, training derivatives can select the earliest small population improvement and the best leading time to a sufficiently small fixed improvement."
kind: theorem
rigor: proved
assumes: ["[[Candidate initializations for a rotated triple]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Cubic correction to the quadratic population drop forecast]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Take [[Candidate initializations for a rotated triple]]. Condition on the fixed task and candidates. Each start must satisfy one of two conditions in the notation of the [[A trainable bias exposes an odd target at second order|population Hessian formula]].

- It is [[A population saddle excited by sampling|an excited saddle]].
- It uses ReLU and $D=0$.

Require at least one excited saddle. These conditions hold almost surely for a list of Gaussian starts using the smooth activation, by [[Smooth rectifiers expose a rotated triple almost surely]]. They can also hold for mixed lists.

Use the [[Quadratic forecast of a population risk drop|quadratic forecast]] or its [[Cubic correction to the quadratic population drop forecast|positive continuation]], using the **same choice** for every candidate. In either case choose the candidate with the earliest predicted crossing of $r_n$, where $r_n\to0$ and $nr_n\to\infty$ deterministically. Break ties in list order. The forecasts use the training sample and the realized initial parameters, without population derivatives. Denote the selected index by $\hat j$. Then

$$\mathbb P\{\tau_{\hat j}(r_n)=\min_j\tau_j(r_n)<\infty\}\ \longrightarrow\ 1.$$

There is also a transfer to fixed levels. For every sufficiently small fixed $r>0$, **still choosing by the shrinking level**, one has

$$\frac{\tau_{\hat j}(r)}{\min_j\tau_j(r)}\ \longrightarrow\ 1\quad\text{in probability}.$$

Here $\tau_j$ is the [[Time to a specified drop in population risk|first passage time]] for start $j$. Define the ratio arbitrarily if a time in it is infinite. The probability of such a case tends to zero.

> [!notation]
> - $\hat j$, $\tau_j$ — selected candidate and first crossing time for a candidate.
> - $D$ — diagonal matrix of scaled label correlations with the initial activation derivatives.

## Proof

**Excited candidates.** The conditional law has finite support and the start is locally smooth. The [[Smooth rectifiers expose a rotated triple almost surely|step bound]] applies. Let $\rho_j>1$ denote the fastest growth factor of an excited candidate. By [[How the initial empirical gradient sets the time to a drop in population risk]],

$$\tau_j(r_n)=\frac{\log(n r_n)}{2\log\rho_j}+O_{\mathbb P}(1),\qquad
\tau_j(r)=\frac{\log n}{2\log\rho_j}+O_{\mathbb P}(1)$$

for all sufficiently small fixed $r>0$ once the candidate is fixed. By [[Predicting a population risk drop from the training gradient and Hessian]], the quadratic forecast agrees with the actual first crossing of $r_n$ with probability tending to one.

For the positive continuation, the initial offset is zero. When the quadratic score $q_t$ is nonpositive it remains unchanged. When positive, its change has absolute value bounded by twice the magnitude of the cubic term $h_t$, since $\sqrt{q_t^2+h_t^2}-q_t\le |h_t|$. By the lower cutoff of one on the estimated growth factor and bounded third derivatives, this is at most a constant times $\lVert z_t\rVert^3$. Through any fixed window around the leading time the [[Predicting a population risk drop from the training gradient and Hessian|uniform displacement estimate]] gives $\sup_t\lVert z_t\rVert=O_{\mathbb P}(\sqrt{r_n})$, including all earlier steps. Thus the changes are uniformly $o_{\mathbb P}(r_n)$. The quadratic forecast has no earlier approach to the level outside a sufficiently wide window except with arbitrarily small probability. Inside the window its leading geometric term divided by $r_n$ stays away from one in the sense that the probability of a tie within a vanishing tolerance tends to zero. This is the same atomless rounding argument as in the [[How the initial empirical gradient sets the time to a drop in population risk|first passage proof]]. Hence the positive continuation also identifies the exact first crossing with probability tending to one.

**ReLU candidates with zero mixed correlations.** The population Hessian is positive semidefinite. Its linearized update has norm at most one. On events of arbitrarily high probability the training gradient at the start and the initial Hessian error have norms at most $C/\sqrt n$ for a fixed constant $C$. For the actual displacement and the affine forecast displacement, each next norm is bounded locally by the preceding norm $a$ plus

$$C'\big(n^{-1/2}+a/\sqrt n+a^2\big)$$

by Taylor expansion. Through $K_0\log n$ steps for any fixed $K_0>0$ both norms are $O_{\mathbb P}(\log(n)/\sqrt n)$. Indeed, substituting the inductive bound $2C' t/\sqrt n$ makes the last two increments together at most $C'/\sqrt n$ for large $n$, and keeps the entire trajectory in the initial sign region.

Then the [[Some rectifier initializations delay learning a rotated triple beyond every sublinear time|zero-correlation calculation inside the region]] gives nonpositive actual drops. This calculation uses only $D=0$, without positive definiteness of $F$. Also $q_t\le C\lVert z_t\rVert^2/\sqrt n$ by the Hessian error and positive semidefiniteness. The positive parts of both forecast scores are at most of order $(\log n)^3/n^{3/2}$ in probability uniformly here, which is $o(1/n)$. Thus no such candidate has either a forecast or an actual crossing of $r_n$ in this interval with probability tending to one.

**Choosing among starts.** All bounds hold simultaneously by a finite union bound, even on a shared sample. Take $K_0$ large enough to cover the excited candidates' crossings at both levels with probability tending to one. This proves exact selection at the shrinking level. It also implies that the selected start has the largest $\rho_j$ among excited candidates with probability tending to one, since any strictly smaller factor costs a diverging number of additional updates. Take $r$ small enough for all the fixed-level estimates to apply. Every maximizer has the same leading fixed-level time, which diverges, and the other candidates are slower with probability tending to one. This gives the ratio claim. ∎

> [!notation]
> - $\rho_j$ — fastest growth factor at candidate $j$.
> - $q_t$, $z_t$, $h_t$ — quadratic drop, affine displacement and full cubic term.
> - $C$, $a$, $K_0$ — local bound, also written with a prime for another bound, preceding displacement norm and time multiplier.
> - $F$ — second moment of the scaled activation vector.

## Remarks

The allowable fixed level can depend on the entire list. The argument supplies no particular fraction of the available gain such as ten percent. It also does not include the cost of evaluating several forecasts, or assert that the chosen start has the best final loss.
