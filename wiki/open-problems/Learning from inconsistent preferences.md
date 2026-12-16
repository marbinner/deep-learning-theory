---
type: open-problem
summary: "When do pairwise judgments suffice to recover several distinct user preferences if the identity of the judge is hidden?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When the pairwise judgments of a population are pooled and the identity of the judge of each judgment is hidden, under what conditions on the population and on the data can several distinct user preferences be recovered from the pooled judgments, rather than only their average?

## The question

The standard way to learn a reward from human feedback pools the pairwise judgments of many users and fits one reward to them, which assumes the preference probability of a context and a pair of responses is the average over users of the per-user preference probability,

$$\mathbb{P}(y\succ y'\mid x)=\mathbb{E}_{u}\left[\mathbb{P}(y\succ y'\mid x,u)\right],$$

so that a single reward reflects the population as well as possible ([[barreto2025capturing]], Section 1), under the averaging assumption of its Section 3 (Equation 2). This is the assumption that individual differences are neglected: the paper's example shows how it leaves users unhappy when the population splits, and formally it ignores the variance of the per-user preference probability. The question this page asks is what can be recovered when that averaging is not wanted and the judge's identity is not recorded.

Fix a population of users, each with their own reward function so that their judgments follow the [[Bradley-Terry model of preferences]] on that reward ([[Rater-specific utilities with Bradley-Terry judgments]]), and suppose each judgment is made by one randomly drawn user over a context and a pair of responses ([[Each context and response pair is shown to one randomly drawn user]]). The judgments are pooled and the identity of the judge of each is hidden. The question is: under what conditions on the population and on the data do the pooled judgments suffice to recover the several distinct reward functions, rather than only their average?

No paper states this question in this form. The papers below recover distinct preferences when the judge's identity is recorded — as a rater id, a scorer id, or a batch of comparisons from the same annotator — or treat the diversity as noise around one true reward. What is missing for a precise statement is a condition on the population, expressed in terms of the reward functions themselves, that tells when the pooled judgments carry enough information to separate the users, and a matching lower bound telling when they cannot.

## What is known

What is known is what can be recovered when the judge's identity is *not* hidden, and what happens when diversity is treated as noise around one reward rather than as distinct objectives.

[[barreto2025capturing]] formalizes the cost of pooling. Under the per-user setting, the gap between the population preference loss of a classifier and its empirical loss on a dataset of $m$ raters with $n$ examples each does not vanish as the examples per rater grow, and grows with the variance of the mean loss across users:

![[The empirical loss of a preference classifier on a rater-labeled dataset is close to the population loss]]

The same holds for the empirical minimizer over a user-aware classifier class:

![[The empirical minimizer of a user-aware classifier class is close to the best in the class]]

The bound is minimized by sampling as many raters as examples, which says that to learn a user-aware reward one should spend the budget on more raters rather than more examples per rater. The paper's reward-feature model then recovers a per-user reward when the rater ids are recorded:

![[A reward-feature model adapted on a user's few judgments predicts that user's preferences better than a non-adaptive reward model]]

[[poddar2024personalizing]] recovers a distribution over rewards indexed by a latent that stands for the annotator's hidden context, but it infers that latent from a batch of comparisons from the *same* annotator — the only requirement over standard RLHF is a set of annotated pairs from the same annotator:

![[A latent-context preference model recovers multi-modal reward distributions that a unimodal Bradley-Terry model averages away]]

[[singh2025fspo]] meta-learns over users, again with scorer-ids that group the judgments by user:

![[Meta-learning over synthetic users personalizes to real users from a few of their judgments]]

[[xue2024diverse]]'s annotators are not identified: a hundred scripted bounded-rational annotators, each a noisy image of one true reward, pool their judgments and no annotator is identified. Every annotator's preferences are computed from one ground-truth reward, so the setting has no distinct objectives for a method to recover; the paper itself claims that a single shared reward is stabilized and approaches the oracle:

![[Reward-model ensembling with a strong latent-space constraint recovers near-oracle performance under diverse bounded-rational annotators]]

## What a solution would have to show

A solution would have to give, for the pooled and unlabelled setting, a condition on the population that is necessary and sufficient — or at least matching up to constants — for the distinct reward functions to be recoverable from the pooled judgments, and it would have to say what is recovered: the individual rewards, or only equivalence classes of users who cannot be told apart by the judgments available.

The results above leave this out in two ways. The user-aware results of [[barreto2025capturing]], [[poddar2024personalizing]] and [[singh2025fspo]] all assume the judge's identity is recorded, as a rater id, a latent inferred from same-user batches, or a scorer id; none of the three bounds what is recoverable when the identity is hidden. The result of [[xue2024diverse]] hides the identity but simulates the diversity as noise around one reward, so it does not exhibit the recovery of genuinely distinct objectives. What a solution must add is a population condition — on how the reward functions differ, and on how the judgments sample them — that tells when the pooled data separates the users, together with a matching impossibility when it does not.

## Approaches tried

Three approaches have been tried, and each stops short of the hidden-identity question.

**Record the judge and model per-user rewards.** [[barreto2025capturing]] keeps a rater id per judgment and fits a reward that is linear in per-user coefficients over shared features; [[singh2025fspo]] keeps a scorer id and meta-learns a policy that personalizes from a user's few judgments. Both recover distinct preferences, but only because the judgments are grouped by user. [[barreto2025capturing]] shows that its bound is minimised by spending the budget on raters rather than examples per rater, and that per-user structure is recoverable from grouped data; [[singh2025fspo]] personalizes from a user's few judgments once scorer-ids group them. Both stop at the point where the grouping is given.

**Infer a latent for the judge.** [[poddar2024personalizing]] infers a latent that stands for the annotator's hidden context from a batch of that annotator's comparisons, and conditions the reward and the policy on it. This recovers a distribution over rewards without recording who the judge is, but the latent is inferred from a batch of comparisons from the same annotator, which is the paper's only additional requirement over standard RLHF.

**Treat the diversity as noise around one reward.** [[xue2024diverse]] pools the judgments of a hundred unlabelled scripted annotators and stabilizes a single shared reward by constraining its latent space and ensembling by confidence. A single reward robust to diverse bounded-rational feedback can approach the oracle; the setting has no distinct objectives to recover beyond that, because its annotators are all noisy images of one true reward.

None of the three answers the question as posed: whether, with the identities hidden and the objectives genuinely distinct, the pooled judgments suffice to recover the several preferences.