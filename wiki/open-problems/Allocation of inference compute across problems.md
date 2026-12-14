---
type: open-problem
summary: "How much can adaptive allocation improve average accuracy when the budget also pays for estimating each problem's difficulty?"
home: "[[Open problems]]"
prerequisites: ["[[Test-time compute scaling]]", "[[Selection with a fallible verifier]]"]
status: open
review: draft
---

> [!open]
> Given a total budget of $N$ attempts spread over $M$ [[pass-fail problems]] whose per-attempt success probabilities are unknown, and where each attempt spent to learn a problem's difficulty is itself one of the $N$, what is the largest expected fraction of problems that any allocation rule solves, and does the gain of adaptivity survive the price of estimating difficulty?

> [!notation]
> - $M$ — the number of problems the budget is spread over; the source of the model below writes it `M` as well.

## The question

A deployment faces $M$ [[pass-fail problems]] and a total budget of $N$ attempts, one attempt being one draw of a candidate solution with its check. The budget pays for everything: every attempt spent learning how hard a problem is and every attempt spent trying to solve it comes from the same $N$. The objective is the expected fraction of problems solved by the deadline. An allocation rule fixes, from the prompt of a problem and the outcomes seen so far, how the next attempt is spent: which problem to work on, and within it whether to draw an independent candidate, to revise, or to search against a verifier.

This is the question of [[Test-time compute scaling|test-time compute scaling]] read across problems rather than within one. Within one problem, [[Test-time compute allocation|the test-time compute allocation]] picks the strategy and its hyperparameters at a budget; here the same budget is shared, and sharing it means choosing how much of it each problem receives before its value is known.

No paper states this question as a conjecture, and the wiki holds no conjecture that states it. The nearest published statement is Snell et al.'s: in actual deployment "we must balance the compute spent in assessing difficulty vs applying the most compute-optimal approach. This is a crucial avenue for future work" ([[snell2024scaling]], Section 3.2); Section 8, under the heading "Assessing question difficulty quickly", returns to it, naming more efficient estimation of difficulty and dynamically switching between assessing difficulty and attempting to solve a question as future work. Neither passage fixes an objective, a budget accounting or a class of rules. What a precise statement is missing: the class of allocation rules allowed (in particular whether a rule may depend on the distribution of difficulties across problems), what "estimate" costs when the check of correctness is exact but the success probability is not, and whether the answer is a worst-case guarantee over problem sets or an average over a stated family.

```figure
id: inference-budget-across-problems
title: One budget, two accounts
about: A schematic of the allocation problem. The budget box holds the total number of attempts N. Two arrows draw from it: one pays for attempts that estimate how hard each problem is, the other for attempts that try to solve the problems. The question asks how large that division may be while the expected number of solved problems is largest.
frame: 0 .. 16 | 0 .. 7.6
text: (1.2,5.2) | Problem 1
text: (1.2,3.8) | Problem 2
text: (1.2,2.4) | Problem M
text: (1.2,1.0) | ...
text: (7.6,6.4) | the budget of N attempts
box: (6.2,0.4) (9.0,1.9) | paying for estimates | grey
arrow: (6.2,1.4) (4.2,3.6) | estimates | grey
arrow: (6.2,1.0) (4.2,2.2) | estimates | grey
arrow: (6.2,0.7) (4.2,0.8) | estimates | grey
box: (12.2,0.4) (15.2,1.9) | solved problems | second
arrow: (9.0,1.4) (12.2,1.4) | attempts that solve | second
```

## What is known

The wiki holds three kinds of partial answer: what adaptivity is worth when the difficulty is known for free, what is gained when the difficulty is estimated and paid for from outside the budget, and what the budget buys on a set of problems when it is spent uniformly.

The first is a bound, in a model in which each problem has an independent random number of attempts until its first correct answer and the allocator sees only pass or fail. Reallocating the budget after seeing outcomes can at most double the expected number of problems solved over the best allocation fixed in advance, and for independent repeated draws the sharp factor is $\mathrm{e}/(\mathrm{e}-1)\approx 1.58$. This wiki's own result, [[Adaptive allocation can nearly double the expected number of problems solved]], is not peer reviewed and stands apart from the published work below.

Two of its assumptions are the whole of the difficulty question. The allocator knows the laws of the first success times, so estimation is free, and the choice of search method within a problem is held fixed, so the bound says nothing about picking revisions over independent draws. Read together, the two leave the question open on its own terms: the model's own rule is that every attempted check, including one used to learn about difficulty, costs one unit of the budget ([[Independent times to a first correct answer]]), while Snell et al. estimate difficulty from 2048 samples per problem outside the budgets they report ([[snell2024scaling]], Section 3.2); no result the wiki holds charges that estimation to the budget it serves.

The second kind measures what a difficulty estimate buys when the estimate is not charged to the budget. On the 500 test problems of MATH with a PaLM 2-S* model, difficulty is the model's pass@1 rate estimated from 2048 samples, cut into five quantiles, and the strategy is chosen per bin and per budget; the allocation then nearly matches a fixed best-of-N baseline with up to four times less compute, in search and in revisions:

![[Compute-optimal allocation gains a factor of four over best-of-N]]

The paper states that estimating difficulty "still incurs additional computation cost during inference" and that its experiments "do not account for this cost" ([[snell2024scaling]], Section 3.2). The factor of four is therefore a gain over a fixed allocation with the estimation paid for separately; the question asks what remains of it when the estimation comes from the budget.

What the budget buys when it is spent uniformly is measured on five task sets by [[brown2024large]]: coverage rises over four orders of magnitude of samples, and on SWE-bench Lite, where unit tests check every candidate, 250 attempts per issue from DeepSeek-Coder-V2-Instruct solve 56% of issues against 15.9% for one attempt (Section 2.1); the paper reports that 11.3% of the SWE-bench Lite problems have flaky test suites that do not give consistent results on the same candidate (Section 4.2.1). That number is a fixed allocation with no estimation, and the check behind it is automatic but not exact, as the paper's own report of the flaky tests says. The same paper also measures the ceiling that selection sets: where no automatic check exists, majority voting and reward-model selection plateau near 100 samples while coverage passes 95% ([[brown2024large]], Section 4.1) — the paper's own words are that verifiers "must be able to find the 'needle in the haystack' and identify infrequent correct samples" (Section 4) — and whether a correct candidate can be recognised is the subject of [[Selection with a fallible verifier]].

![[Selection methods plateau while coverage keeps rising]]

## What a solution would have to show

The bound above is the shape an answer would take: a constant, or a function of the budget and the number of problems, that no allocation rule can beat in expectation, matched by a rule that attains it. For the question as stated the constant must account for estimation, so a solution would have to show one of two things.

Either a guarantee that survives paid estimation: an upper bound on the expected fraction solved by any rule that spends $N$ attempts in total, of which the attempts used to learn difficulties are a part, together with a rule that meets it; and a statement of how the bound depends on the number of problems $M$, the budget $N$ and the spread of the success probabilities. A worst-case version would exhibit two families of problems, indistinguishable by any budget-limited probing, on which the best rules do differently; an average version would fix a family of difficulty distributions and compute the sharp factor for it. The factor $\mathrm{e}/(\mathrm{e}-1)$ of the free-estimation model is what such a bound would have to reduce to as the cost of estimation goes to zero, and the factor $2$ is what it would have to stay below.

Or a separation: a family of problem sets on which every rule that pays for its estimates does no better, in expectation, than the best fixed allocation chosen with hindsight, so that adaptivity across problems is not worth its price. A single measured instance would already be evidence: the fourfold gain of [[Compute-optimal allocation gains a factor of four over best-of-N]] charged with the 2048 samples per problem that its difficulty estimate uses, against the best fixed allocation at the same total budget.

An experiment would report, at several budgets and several numbers of problems, the expected fraction solved by the fixed allocation, by an oracle allocation that knows the difficulties, by a rule that estimates them from the budget, and by the best rule of the free-estimation model, all under the same total count of attempts and the same check.

## Approaches tried

- **Estimate first, then allocate.** [[snell2024scaling]] (Sections 3.2, 5.3 and 6.2) bins problems by pass@1 from 2048 samples, chooses the best strategy per bin from a validation fold, and reports up to a fourfold saving over best-of-N. It went as far as showing that bins from a verifier's scores are close to the oracle ones; it stopped before charging the 2048 samples to the budget, which the paper names as a limitation.
- **Spend uniformly and check.** [[brown2024large]] (Sections 2.1 and 4.1) spends the budget the same way on every problem and measures what it buys: 15.9% to 56% on SWE-bench Lite with automatic checks, and a plateau of the selection rules near 100 samples on MATH and GSM8K without them. It does not reallocate, and its coverage numbers assume an oracle that recognises a correct sample.
- **Bound the value of reallocation.** [[Adaptive allocation can nearly double the expected number of problems solved]] proves the factors $2$ and $\mathrm{e}/(\mathrm{e}-1)$ in a model in which the difficulty laws are known and estimation is free. It bounds the gain from moving attempts between problems and holds the within-problem choice fixed; the price of estimating the laws is outside the model.
