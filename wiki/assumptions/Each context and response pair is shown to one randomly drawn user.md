---
type: assumption
summary: Each preference example shows one context and response pair to one user drawn at random from the population, and that user's choice is the label; no example is judged by more than one user.
axis: target
source: "[[barreto2025capturing]]"
locator: "Section 2"
review: draft
---

A preference dataset is built one example at a time: a user is drawn from the population, then $n$ contexts, then two responses per context, and the drawn user ranks them; the whole process is repeated once per user block. Every context-response pair is shown to exactly one user, whose choice is the label of that example, and no example carries the judgments of more than one user. The judgments are pairwise: each label is one user's choice between two responses to one context, and nothing else about the user enters the example.

> [!notation]
> - $h$ — a user of the population: the judge whose preference a label records.

```quote
Given a context $x\in\mathcal{X}$ and two responses $(y,y^{\prime})\in\mathcal{Y}^{2}$, we can ask a user $h\in\mathcal{H}$ for their preferred option. We use $y\succ y^{\prime}|x,h$ to indicate that $h$ prefers $y$ over $y^{\prime}$ given $x$ [...]. We encode this outcome with the value $z=1$, and encode the opposite preference as $z=0$. [...] First, a user is sampled, $h\sim\mathcal{D}_{\mathcal{H}}$. Second, $n$ contexts are sampled [...] Third, for each context $x_{i}$, two responses are sampled [...] We then show each of the $n$ resulting tuples $(x_{i},y_{i},y^{\prime}_{i})$ to $h$, who ranks them by sampling $z\sim\mathcal{D}^{h,x_{i},y_{i},y^{\prime}_{i}}_{\mathcal{Z}}$ [...] This entire process is repeated $m$ times, resulting in the dataset $S_{0}\coloneq\{(x_{i},y_{i},y^{\prime}_{i},z_{i})\}_{i=1}^{mn}$.
```

## Remarks

- The condition is about how the data is collected, not about what the users are: the users may be homogeneous or heterogeneous, and this assumption holds either way. What it rules out is a dataset in which one pair carries several judgments, which would let the identity of a judge be read off the disagreement of its labels.
- The source draws the two responses of each pair from the drawn user's own response distribution, which conditions that distribution on the user of the block; [[The user of each block draws its own contexts and response pairs independently]] records this part of the sampling.
- A [[Bradley-Terry model of preferences|Bradley-Terry]] reward fitted under this condition models the probability of a choice averaged over users, equation (2) of the source, and the source points out that it thereby neglects the variance of the per-user preference probability.