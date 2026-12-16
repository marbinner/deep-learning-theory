---
type: foundation
summary: The worst-case risk of the best estimator over a class of targets is a minimax lower bound, and nearby hard targets reduce its proof to hypothesis testing.
aliases: [Minimax risk lower bounds]
home: "[[Foundations]]"
prerequisites: ["[[Supervised learning setup]]"]
review: draft
---

> [!claim]
> A **minimax lower bound** is a positive lower bound, at a given sample size, on the worst-case risk of the best estimator over a class of problems. It applies to every estimator, not only to a named algorithm. Both lower-bound proofs on this page reduce estimation to testing among nearby targets: the targets are far enough apart that a good estimate reveals which one occurred, but their data laws remain hard to distinguish.

A lower bound asks what information the sample contains, rather than what one algorithm extracts from it. Its quantity is the worst-case risk over a target class, and the minimax notation writes that class explicitly. This page defines the quantity and records two published lower bounds, each proved by reducing estimation to testing among nearby hard targets: the first uses separated Hölder bumps inside a composition class, and the second uses sign patterns of disjoint bumps inside a Besov ball.

## Definition

The **minimax risk** over a class of problems is the worst-case risk of the best estimator over the class:

![[Minimax risk]]

The two sources use two sample-size symbols. Schmidt-Hieber writes $n$ for the number of regression observations, while Anato, Sakai and Imaizumi write $N$ for the context length of one task and $T$ for the number of pretraining tasks; the page uses $N$ and $T$ in the sense of [[Minimax risk]], from the in-context setting. The first lower bound is a statement about $n$; the second is a statement about $N$ and holds for every $T$.

The first construction is a concrete lower bound in nonparametric regression over a class of composition targets.

![[The compositional minimax rate is a lower bound for every estimator]]

Its rate is the worst of the effective one-dimensional smoothness rates of the composition. The statement covers every estimator, including sparse deep ReLU networks, but it requires a design density bounded above and below and the nesting condition on active-variable counts.

The second construction is the worst-case logic of a minimax lower bound in in-context nonparametric regression.

![[No in-context rule beats the minimax rate over Besov balls]]

Its lower bound is over every measurable learning and prediction rule, with no architectural restriction, and it holds for every pretraining budget $T$. The hard task distribution may depend on the context length $N$, so the statement is a worst-case benchmark over task distributions, not a lower bound for one fixed distribution; the source says it establishes optimality in the context size but does not establish optimality of the sufficient pretraining budget.

## Facts used in this wiki

> [!notation]
> - $\varepsilon$ — a sign pattern of the constructed Besov-ball targets, and $\varepsilon'$ a neighbouring sign pattern differing in one coordinate; the two constructed targets are $f_\varepsilon$ and $f_{\varepsilon'}$, and $P_{\varepsilon}$ and $P_{\varepsilon'}$ are their data laws.
> - $s$ — the smoothness index of the Besov ball of the target, as in [[Target in a Besov ball on the unit interval]]; the rate of the lower bound is the one-dimensional rate $N^{-2s/(2s+1)}$ of that smoothness.
> - $a$, $c_0$, $u$ — constants of the source's construction: the amplitude of the bumps, the number of bumps the proof chooses, and an upper bound of the design density; they enter the middle term of the KL bound below.

### Reduce a lower bound to a testing problem

Each source proves its lower bound by building many hard targets in the class whose data laws are close, so that no estimator can tell the targets apart and pay for every mistake it cannot avoid.

In the first source, the target family is built from Hölder bumps with disjoint supports. A Varshamov–Gilbert bound supplies many pairwise separated members, and the Kullback–Leibler divergence between their Gaussian regression laws is controlled by the sample size times their squared $L^2$ distance. The source then applies a multiple-testing theorem of its reference [73] (Tsybakov), verifying in its construction the two conditions of that theorem: the pairwise separation of the family (condition (i)) and a bound on the sample size times the squared $L^2$ distances (condition (ii)); the theorem then gives the lower bound over every estimator.

In the second source, the target family is a finite collection of Besov-ball functions indexed by signs on disjoint bumps. For neighboring sign patterns $\varepsilon$ and $\varepsilon'$ that differ in one coordinate,

$$
\operatorname{KL}(P_{\varepsilon},P_{\varepsilon'})
=\frac{N}{2\sigma^2}\lVert f_\varepsilon-f_{\varepsilon'}\rVert_{L^2(\mu_X)}^2
\leq \frac{2Na^2 u\, c_0^{-(2s+1)}}{\sigma^2}
\leq \frac18,
$$

where $\sigma$ is the noise level of the source (written `$\sigma_\xi$` there), $a$ the amplitude of the bumps, $u$ an upper bound of the design density and $c_0$ the number of bumps the proof chooses. Pinsker's inequality then bounds the total-variation distance by $1/4$. The proof decodes each sign from an estimator and shows that each wrong coordinate contributes a fixed multiple of $N^{-2s/(2s+1)}$ to the integrated squared error; averaging over the uniform sign vector gives the average error probability $3/8$, and integrating over the query and summing over the coordinates gives the lower bound.

### A lower bound is not an algorithm

A minimax lower bound says that no estimator can beat the stated rate uniformly over the class. It does not say that a particular estimator attains the bound, that an efficient algorithm exists, or that the hard target occurs for every target in the class. In the Besov example the hard distribution may depend on $N$ (the source says so at the end of the proof of Proposition G.2); in the compositional example the source states the upper bound separately, in Theorem 1.

### Matching upper bounds make the rate sharp

A lower bound becomes a minimax *rate* only when an estimator has a matching upper bound up to the claimed equivalence. Each source makes the pairing itself: the first source pairs the lower bound of its Theorem 3 with the near-minimising network estimator of its Theorem 1, and the second source pairs Proposition 3.3 with the transformer empirical risk minimizer of its Theorem 3.1, calling the rate optimal up to logarithmic factors (its Section 3.2).

## Where it is used

- [[Nonparametric regression with deep networks]] uses the compositional lower bound to show that its near-minimax upper bound cannot be improved in rate over the stated class.
- [[In-context learning of function classes]] uses the Besov lower bound to show that the transformer upper bound is optimal up to logarithmic factors, for every rule and every pretraining budget $T$, independently of architecture.
- Results that state a minimax rate for another class should name the target class, the risk, the sample size, and whether the comparison is up to constants or up to logarithmic factors. The two examples show why these details matter: one bound is in $n$ for a regression sample, and the other is in $N$ for a task prompt.
