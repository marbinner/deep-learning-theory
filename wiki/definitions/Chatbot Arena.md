---
type: definition
kind: object
family: benchmark
summary: An open platform on which users vote for the better answer of two anonymous large language models, and the models are ranked by a Bradley-Terry score fitted to the votes with confidence intervals.
source: "[[chiang2024chatbot]]"
locator: "Sections 3, 4 and 5"
measures: how often a model's answers are the preferred one of anonymous users in open-ended questions, which a higher Bradley-Terry score says happens more often
domain: [language, other]
metric: A Bradley-Terry score per model, fitted by reweighted maximum likelihood on the pairwise votes, with confidence intervals and an approximate ranking
review: draft
---

**Chatbot Arena** is a benchmark platform that collects pairwise human votes on open-ended questions and ranks the models by them. In each battle two anonymous models answer a question written by the user, and the user votes for the preferred answer or marks a tie. Each model carries a score, a Bradley-Terry coefficient $\xi_m$, which is the parameter of the logistic model of the votes

$$\mathbb{P}(\text{model } m \text{ is preferred in a battle against } m') = \frac{1}{1 + \mathrm{e}^{\xi_{m'} - \xi_m}},$$

fitted by (reweighted) maximum likelihood on the votes, and the paper reports an approximate ranking with confidence intervals that account for the estimation uncertainty.

> [!notation]
> - $\xi_m$ — the Bradley-Terry score of model $m$: the coefficient that, with the scores of all other models, gives the probability that the voters prefer $m$ in a battle against them.
> - $\alpha$ — the level of the confidence intervals of the ranking: the intervals contain the true scores with probability at least $1-\alpha$.

```quote
In each battle, two anonymous models are sampled. [...] After models provide their answers, user compare them side-by-side and vote for the preferred answer. [...] Finally, we remark that previous evolutions of our online interface have reported different ranking scores, such as the Elo score (Elo, 1967) instead of the BT coefficients. We made this change because the BT coefficients are better for the purpose of statistical estimation.
```

## Remarks

- The source reports the size of the data at January 21, 2024: 243,329 conversations from 90,051 users over 149 languages, among 50 models, with 1.3 turns on average (Table 1). The number of items grows as the platform runs, so the entry leaves it out.
- Earlier evolutions of the platform's interface reported Elo scores; the paper changed to the Bradley-Terry coefficients because they are better for statistical estimation (Section 4).
- The paper estimates the win matrix and the Bradley-Terry coefficients with confidence intervals from a sandwich variance estimate, and reports an approximate ranking whose intervals contain the true scores with probability at least $1-\alpha$, so that with high probability no model's performance is understated (Section 5). Model pairs are sampled by an active rule that picks the pair with the largest expected reduction in confidence interval size (Equation 9).
- The paper notes that the user base may be biased towards LLM hobbyists and researchers, that the prompts come mainly from its online chat interface, and that the platform assesses helpfulness but not safety (Section 8).
