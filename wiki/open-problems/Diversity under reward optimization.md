---
type: open-problem
summary: "When does improving the probability of one correct solution make other correct strategies too rare to learn on a later task?"
home: "[[Open problems]]"
prerequisites:
  - "[[Reinforcement learning with verifiable rewards]]"
  - "[[Group relative policy optimization]]"
  - "[[Coverage of repeated sampling]]"
status: open
review: draft
---

> [!open]
> When a language model has several correct reasoning strategies for a problem and [[Reinforcement learning with verifiable rewards|RLVR]] rewards all of them equally, when does optimizing the probability of one correct strategy make another correct strategy too rare to be sampled and learned on a later task that requires it? What conditions on the initial probabilities of the strategies, the finite rollout-group size, KL regularization, and the shift between the source and later tasks separate a strategy that can be recovered from one that has become unlearnable?

## The question

A language model produces a distribution over completions, and for a prompt with a verifiable answer several distinct completions or reasoning strategies can all pass the verifier. Because a correctness verifier gives the same reward to every correct completion, the [[Reinforcement learning with verifiable rewards|RLVR]] objective asks only that the policy put more probability on the set of correct outputs; it does not by itself choose how probability is distributed inside that set. In practice, [[Group relative policy optimization|GRPO]] and related on-policy methods estimate the policy gradient from a finite group of completions sampled from the current policy. A correct strategy that is rare enough to be missing from most groups receives little or no direct gradient, while the probability of a more frequently sampled correct strategy rises; once the rare strategy becomes sufficiently under-sampled, later on-policy updates may no longer bring it back. The question is what happens next when a later task requires that suppressed strategy: is it still sampled often enough to be learned, or has reward optimization made it effectively unavailable?

The question needs a setting that the papers opened here do not share. "Correct strategy" is described in different ways: distinct final answers (as in pass@$k$ and diff@$k$ measurements) or disjoint sets of discrete response modes in a controlled policy; a related but different construction is the partition of math problems into difficulty subsets by accuracy. A precise version would have to fix an equivalence class of correct strategies, the source-task distribution on which one strategy is reinforced, the later-task distribution and how it differs from the source, the rollout-group size and the number of updates available, and what counts as "learned" or "recovered": the strategy appearing in a rollout group, its probability returning above a threshold, or the later task's success rate improving. It would also have to say whether the suppression is measured in expectation over sampling noise or for a particular run.

No paper opened for this page states this question as a conjecture, and the wiki holds no conjecture that states it. The closest published statements are separate pieces: [[lochab2026uniform]] shows that the unregularized RLVR objective is indifferent to the distribution among correct outputs; [[li2026preserving]] shows in a controlled model that finite on-policy sampling breaks symmetry between equally rewarded modes and that under-sampled modes rarely recover; [[huang2026theory]] proves that even with exact gradients the best response can become exponentially rare while the reward rises, and that resetting the reference of the KL penalty prevents this on most prompts if each round of training is solved accurately; [[yue2025does]] and [[song2025outcome]] measure declining coverage and diversity in language models and on unsolved questions; and [[nguyen2026primacy]] relates difficulty and pretraining bias to limited improvement on hard problems. None of these follows a correct strategy that was suppressed during reward optimization into learning on a later task that requires it.

## What is known

The published results give five kinds of partial answer: the objective alone leaves the allocation among correct solutions open; finite on-policy sampling can select one mode and rarely restore an under-sampled one; in a constructed example a good response becomes rare without any sampling, and a change of the KL penalty prevents it; language-model experiments show that coverage and answer diversity shrink during RLVR; and a pretraining bias or lazy regime can make harder problems learn much less readily than easier ones.

The objective-level result is a theorem for the unregularized RLVR objective, with KL coefficient zero. It says that every policy supported on verifier-accepted correct outputs is a global maximizer and stationary point, so collapsed and uniform-correct policies are indistinguishable to the objective. The source says the choice among stationary points is determined entirely by optimization dynamics, not by the objective itself.

![[RLVR is indifferent to how probability mass is distributed among correct solutions]]

The controlled finite-sample experiment supplies a dynamical mechanism and a threshold on expected samples per rollout group. Its setting is a 300-state categorical policy, not a language model; its two correct modes are disjoint and equally rewarded.

![[Finite on-policy sampling suppresses under-sampled correct reasoning modes]]

Sampling is not the only cause. In the next theorem nothing is sampled: the gradient is exact, and still the best response becomes rare on the way to a higher reward. The example is constructed and has one prompt. The best response competes with a decoy that earns slightly less and starts out twice as likely.

![[Exact policy gradient can make the best response exponentially rare while the reward rises]]

The logit of a response moves in proportion to the probability of that response. The decoy is ahead at the start, so its logit rises faster, and it ends up with nearly all of the probability, with most of what the best response had at first. The KL penalty to the base model does not help here. If its weight is more than about twice the accuracy asked for, the policy never settles within that accuracy; whenever it is weak enough for the policy to settle there, the collapse comes first. The loss is not final. A policy that settles within the accuracy has found the best response again, but this takes exponentially many steps.

The example differs from the question of this page in two ways. First, its two good responses are not rewarded equally. If a verifier passed both, the objective would give no reason to bring the rarer one back, by the indifference stated above. Second, the recovery relies on the exact gradient. A method that learns from samples has to draw the rare response before it can reinforce it, and the theorem does not cover sampling.

The same paper proves that a change of the penalty prevents the collapse on most prompts. The current policy, and not the base model, becomes the reference of the KL penalty in every round of training. The penalty can then be strong while the policy still improves from round to round.

![[Resetting the reference keeps a best response at least half as likely as in the base model on most prompts]]

The bound is on the probability of all best responses together. For several strategies that are rewarded equally it bounds their sum and not the share of each, which is what this page asks about. It also assumes that every round is solved accurately. One algorithm is proved to do so from samples, in a number of steps and samples that is polynomial in the inverse accuracy, for softmax policies over fixed features with a reward that is linear in the same features ([[Policy gradient with reference resets needs polynomially many steps on softmax policies over fixed features]]).

The language-model evidence shows the coverage side of the phenomenon. On mathematics, code and visual-reasoning benchmarks, RLVR raises the probability of a correct response at low sample counts, but base models catch up and surpass the RLVR models at large sample counts, indicating that the base model solves a broader set of problems. The result is measured from released models and finite pass@$k$ curves.

![[RLVR raises single-sample accuracy while narrowing coverage at large k]]

A second measurement follows diversity during RL training itself. On MATH and a DAPO subset with two base or instruction-tuned models, RL training eventually solves fewer training questions than the base model at the same sample budget, and the cumulative number of distinct answers is lower than the base model's even on unsolved questions. Diversity here is measured by distinct final answers under a math verifier, and the unsolved questions are in the same training set; this is a transfer of degradation across questions, not a test on a later task.

![[RL training reduces answer diversity on unsolved math problems]]

Two experiments connect difficulty and pretraining bias to coverage. The controlled MNIST experiment varies pretraining skew and compares RLVR from a pretrained initialization with RLVR from random initialization, finding coverage shrinkage for the pretrained model under the easy and uniform fine-tuning distributions, while learning on hard examples initially improves Pass@$k$ before declining with prolonged training as easy examples are forgotten.

![[Primacy bias shrinks coverage during RLVR from a pretrained initialization]]

The large-scale experiment on Qwen2.5-3B-Instruct and MATH reports that RLVR mainly improves easy subsets, that hard subsets gain little even when trained on alone, and that training only on hard examples can expand Pass@$k$ on problems the base model never solves while prolonged training forgets easy problems. Difficulty there is measured by the final policy's accuracy rather than by the presence of a specific suppressed reasoning strategy.

![[RLVR improves easy problems while hard-only training forgets them]]

The objective is indifferent to the distribution among correct outputs ([[lochab2026uniform]]); in a controlled 300-state model finite sampling suppresses under-sampled modes ([[li2026preserving]]); in a constructed example exact policy gradient makes the best response exponentially rare, and resetting the reference keeps the best responses together at least half as likely as in the base model on most prompts ([[huang2026theory]]); released RLVR models can have narrower coverage than base models ([[yue2025does]]) and lower answer diversity during training ([[song2025outcome]]); and pretraining bias or hard-only training can lead to coverage shrinkage or forgetting ([[nguyen2026primacy]]).

## What a solution would have to show

The open question concerns both the dynamics that suppress an initially available correct strategy during reward optimization and the sampling and learning dynamics of a later task on which that strategy is needed. A statement about it would need an operational definition of a correct strategy or mode and a criterion for when it is too rare to learn, such as the expected number of samples per rollout group falling below a stated threshold, recovery failing within a stated budget, or the later task's accuracy failing to improve under a stated training procedure.

A theoretical answer could take the form of a model in which a policy has several verifier-accepted strategies, on-policy updates use a finite rollout group and a correctness reward, and a later task changes the distribution of prompts or the usefulness of the strategies. It would need to prove one side or the other of a boundary: for example, a condition on the initial strategy probability, rollout-group size, KL regularization and number of source-task updates that guarantees the later task samples the strategy often enough to learn it, or a condition under which no on-policy procedure of the given group size and budget can recover it. The result would also have to relate the answer to the transition between tasks, since a task whose base policy still samples the rare strategy with appreciable probability differs from one where the base policy also has a small probability for it.

An empirical answer could be a two-task experiment with rewarded strategies whose identities are observable. On a source task with at least two correct modes, RLVR with a finite rollout group would be trained until one mode becomes rare, and the same model would then be evaluated or trained on a later task where the suppressed mode is the route to reward or to higher Pass@$k$. The experiment would have to vary the initial mode probability, rollout-group size, KL coefficient, number of source updates and distance between tasks, compare with a base-model control that did not undergo the source-task optimization, and report whether the suppressed mode reappears in rollouts and whether the later task learns to use it. [[song2025outcome]] uses the final answer as a proxy to measure the diversity of generations (Section 2.2).

The theorems of [[huang2026theory]] show what such a boundary can look like. In their example the bounds on the depth of the collapse and on the number of steps are explicit in the accuracy, and they hold for every weight of the KL penalty with which the policy reaches that accuracy. Three things that the question needs are left out: strategies that are rewarded equally, a later task and, for the collapse, gradients estimated from a finite group of samples.

The controlled experiment has two discrete modes and no later task. The language-model measurements use final-answer diversity on fixed training or test sets and do not train on a later task requiring a suppressed strategy. The primacy-bias experiments vary problem difficulty rather than tracking one suppressed strategy, and report that hard-only training expands Pass@$k$ on base-unsolvable problems at the cost of forgetting easier problems. No result opened here gives a threshold for later-task learnability as a function of the rollout group, the KL coefficient and the initial mode probability.

## Approaches tried

- **Measure coverage and diversity.** [[yue2025does]] compares base and RLVR models by pass@$k$ on math, code and visual reasoning, and [[song2025outcome]] compares RL training with base-model sampling at equal sample budgets on math. Both document narrower coverage or lower answer diversity.
- **Repair the objective.** [[lochab2026uniform]] identifies objective indifference and derives a uniformity penalty on correct outputs, proposing Uniform-Correct Policy Optimization; the paper reports improved Pass@$K$ and diversity with competitive Pass@1 on 1.5B–7B math models and five math benchmarks. Its theory and controlled experiment analyze the unregularized objective and finite discrete policies; it does not test later-task recovery.
- **Replay base-model strategies.** [[li2026preserving]] proposes Targeted Adaptive Replay, which stores diverse correct base-policy trajectories and selectively reinforces them when the current policy suppresses them. Across six math benchmarks and two Qwen2.5 model scales it reports better reasoning-diversity balance and reduced forgetting of base-model correct solutions; the memory bank is finite and the experiments concern training on math benchmarks, not a later task requiring a suppressed mode.
- **Reset the reference of the KL penalty.** [[huang2026theory]] analyses methods that penalize the distance to the current policy, renewed in every round, and not to the base model. It proves that they keep a best response within reach on most prompts if each round is solved accurately, and that a stylized PPO without clipping solves them so for softmax policies over fixed features with a reward linear in the same features. In practice [[Prolonged reinforcement learning (ProRL)|ProRL]] resets its reference. The analysis asks for many gradient steps in each round, and it follows neither single strategies nor a later task.
- **Explore outcomes.** [[song2025outcome]] proposes historical UCB-style bonuses on final answers and batch exploration that penalizes within-batch repetition, reporting accuracy and test-time diversity gains over GRPO on math benchmarks. The theory is a model of outcome-based bandits, and the experiments do not follow a mode into a later task.
- **Change the difficulty mix.** [[nguyen2026primacy]] trains Qwen2.5-3B-Instruct on easy, hard and mixed MATH subsets and reports that hard-only training expands Pass@$k$ on base-unsolvable problems while prolonged training forgets easy problems (Section 6.1).
