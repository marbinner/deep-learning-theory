---
type: open-problem
summary: "How does the probability of finding a correct solution scale with the number of samples when a search tree reuses intermediate steps?"
home: "[[Open problems]]"
prerequisites: ["[[Test-time compute scaling]]"]
status: open
review: draft
---

> [!open]
> For a fixed model and problem, how does the probability of finding a correct solution grow with a budget of samples when the samples share intermediate steps — as a search tree reuses prefixes — and how does that growth compare with the growth of $k$ independently drawn samples, which the wiki's statements bound?

## The question

Fix one problem, a language model and a sampling rule, and count the number of steps the model generates, the budget $k$. A procedure is **independent** if it draws $k$ complete solutions with no conditioning on any of the others: this is [[repeated sampling from a language model]], and [[coverage of repeated sampling]] is the quantity it is measured by. A procedure is **dependent** if it reuses intermediate steps, so that some candidate solutions are continuations of prefixes drawn earlier, as [[Monte Carlo tree search]] and the tree-search variants below do. The question asks, for the same budget, how the probability that at least one candidate is a correct solution compares between the two, and what controls that comparison.

No paper states this question as a conjecture, so this page states no conjecture of its own for it. It is nevertheless precise enough that an answer could be recognized. A **scaling law** for the dependent case would give the probability that a budget of $k$ generated steps contains a correct solution as a function of $k$ and of quantities of the model and the search rule — the prefix distribution, the branching rule and the correctness of a solution given a prefix — up to explicit constants, or would prove that no such function of those quantities exists. An **upper bound** would prove that no dependent procedure with budget $k$ exceeds a stated probability, and a **separation** would exhibit one problem and one model for which the independent procedure at the same budget does strictly better, or strictly worse, with numbers that can be compared.

## What is known

There is no statement of the literature on this page yet: none of the papers below measures the probability of a correct solution for a search tree as a function of the number of generated steps. The wiki's own proposition bounds the same quantity — the probability that at least one candidate is correct — for one exact model of dependence, a shared prefix with independent continuations, sharply, with both bounds attained; the page sets this against the independent baseline as its dependent counterpart. What the wiki holds is a bound for that model — a proposition of this wiki's own, listed under "Research on this topic" on [[Test-time compute scaling]] — measurements of the independent baseline, and comparisons of whole search procedures in which dependence and selection change together.

The bound is for a search that draws one random prefix and then $k$ continuations from it independently, the condition [[Independent continuations of a shared random prefix]]. Write $\mu$ for the chance that one continuation succeeds and $\nu$ for the chance that two continuations of the same prefix both succeed, as the proposition does. The proposition ([[Two success probabilities bound coverage after a shared prefix]], of this wiki) bounds the probability that at least one of the $k$ continuations succeeds in terms of these two numbers, sharply: each bound is attained by one law of the conditional success probability at every budget at once.

Two features of this result matter for the question. First, the two inputs $\mu$ and $\nu$ are not one number: at fixed $\mu$, the coverage in the budget $k$ ranges over an interval whose ends the two bounds give, and the bounds are attained by two different laws of the conditional success probability. Two laws of the conditional success probability with the same two moments therefore give different coverage curves, and the two moments together do not determine the curve; this is a fact about the bound, and this page reads it as an instruction for a measurement (below). Second, the proposition is proved for one exact sampling scheme — a single shared prefix, a fixed number of continuations, and no adaptation to outcomes; a search that expands its most promising branch more often, such as the tree searches below, falls outside it.

> [!notation]
> - $\mu$ — the chance that one continuation of the shared prefix succeeds.
> - $\nu$ — the chance that two continuations of the same prefix both succeed.

The independent baseline is a measurement, not a computation. With $k$ samples drawn independently, coverage of pass-fail problems rises over four orders of magnitude, and the paper that measures it fitted the curve with an exponentiated power law and reported that the relation is often close to log-linear but not everywhere:

![[Coverage grows nearly log-linearly with the number of samples]]

The paper restricts itself to independent draws — "all attempts to a problem are generated independently of one another using the exact same prompt and hyperparameters" — and lists conditioning attempts on earlier ones as a direction for future work, together with solution diversity and multi-turn interactions ([[brown2024large]], Section 5). Its coverage measurement is therefore the independent end of the comparison, with no dependent procedure measured against it at the same budget.

Whole search procedures have been compared against the independent baseline, but the comparisons mix the dependence of the candidates with the selection rule that scores them:

- [[snell2024scaling]] (Section 5.2) runs beam search against a process reward model and a lookahead variant of it, in which candidates share prefixes and a verifier decides which prefixes survive; at low generation budgets beam search outperforms best-of-N, and as the budget grows the improvements diminish and beam search often underperforms the independent baseline (Section 5.3, Figure 3). On the easiest difficulty bins, beam search degrades as the budget increases, which the paper says suggests signs of exploitation of the reward model's signal (Section 5.3).
- [[wu2025inference]] (Section 3.1.2) proposes Rebase, a tree search that expands each node in proportion to a softmax of its reward-model score, and reports it as the compute-optimal strategy at all the budgets it measures on MATH (Section 4.3, Figure 4), and as reaching higher accuracy than sampling with weighted voting at 7 times less compute with the 7B model (Table 1). Its theorems prove that the accuracy of majority voting (Theorem 1) and of weighted majority voting (Theorem 2) converges almost surely as the number of samples grow ([[Majority voting converges to the model's most probable answer]]), and they cover sampling and not tree search: the paper leaves the analysis of its tree search to future work (Section 4.3).

These comparisons count the budget in generated samples or FLOPs, differ in the selection rule on the two sides, and measure the accuracy of the selected answer rather than the probability that the budget contains a correct solution; the page reads them as not isolating the dependence.

## What a solution would have to show

The first step is a measurement at a fixed budget on one problem distribution, comparing the probability that the budget contains a correct solution under a tree search that reuses prefixes and under independent draws, with the selection rule held out of both sides, so that the comparison is about the proposals and not about the scoring. The wiki's bound shows that two procedures with the same per-continuation success probability can have different coverage curves; the page reads this as a reason for such a measurement to record the second moment as well as the first.

A theory would then have to say what the prefix distribution and the branching rule do to the law of coverage in the budget. The proposition covers one prefix and fixed continuation counts; a search that adapts its branching to earlier outcomes needs its own statement, since the condition [[Independent continuations of a shared random prefix]] says that a search that expands its most promising branch more often can violate it. A separation result — a problem and a model on which the two procedures differ at every budget, in a direction that is proved — is what the page asks for as the strongest form of an answer.

## Approaches tried

- **One prefix, many continuations.** The wiki's proposition is exact for this scheme and shows that the two moments $\mu$ and $\nu$ determine sharp bounds for every budget at once. It stops at a single shared prefix: the allocation claim covers a fixed number of independent prefixes, and no adaptation.
- **Beam and lookahead search against a process reward model.** [[snell2024scaling]] (Sections 5.2 and 5.3) measured both at budgets up to 256 generations on the 500 test questions of MATH with PaLM 2-S\*: beam search outperforms best-of-N at small budgets and often underperforms it as the budget grows; on the easiest bins beam search degrades as the budget increases. The paper says the diminishing returns are likely due to exploitation of the reward model's predictions, and reports no coverage for the candidate set of a search, and nothing about whether the sharing of prefixes is part of the cause.
- **Reward-balanced tree search.** [[wu2025inference]] (Section 3.1.2) grows a solution tree whose nodes are expanded in proportion to a softmax of their reward scores, and reports it as compute-optimal against sampling and MCTS at the budgets it measures. The paper proves no statement about the tree search; on MATH, MCTS underperforms the sampling-based methods at every compute budget (Section 4.3, Figure 4), and it is excluded from the GSM8K comparison because of its poor compute-accuracy trade-off (Figure 5).
- **Independent sampling as the baseline.** [[brown2024large]] measures coverage of independent samples over four orders of magnitude and fits it with an exponentiated power law; it names conditioning on earlier attempts as future work (Section 5). Its numbers are the independent end of the comparison this page asks about.
