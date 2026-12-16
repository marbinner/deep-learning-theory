---
type: open-problem
summary: "What evidence from a finite number of samples distinguishes learning a new solution strategy from making a previously rare one more likely?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> Given paired samples from a base language model and an RLVR-trained model on a finite set of tasks with verifiable answers, when can a finite-sample test establish that RLVR has made a correct solution available that the base model had zero probability of producing — discovery of a new solution strategy — rather than increased the probability of correct solutions the base model could already produce with positive probability — reweighting?

> [!notation]
> - $\mu_{\mathrm{B}}$ — the base model's distribution over completions of a fixed task, at a fixed decoding policy.
> - $\mu_{\mathrm{R}}$ — the post-RL model's distribution over completions of the same task, at the same decoding policy.

## The question

No paper states this question with a formal notion of solution strategy, so there is no published conjecture to embed. What the sources provide are operational surrogates: the set of correct completions that a sampling distribution assigns positive probability, or the fraction of tasks on which a model succeeds at a given sampling budget.

For a fixed task and a fixed decoding policy, call the base model's distribution over completions $\mu_{\mathrm{B}}$ and the post-RL distribution $\mu_{\mathrm{R}}$. Under **reweighting**, the two distributions have the same support of correct completions, and RL only changes the probability mass assigned to those completions — for example by multiplying the mass of every correct completion by a common factor. Under **discovery**, at least one correct completion or reasoning strategy has positive probability under $\mu_{\mathrm{R}}$ and probability zero under $\mu_{\mathrm{B}}$. A finite number of samples can never show that a probability is exactly zero: it can only put an upper confidence bound on the base model's success probability, or exclude reweighting within a stated class of reweightings.

The sources also disagree on what is observed at large sampling budgets. [[yue2025does]] reports that base models overtake their RLVR-trained counterparts on pass@$k$ as $k$ grows and that RLVR narrows reasoning coverage. [[liu2025prolonged]] reports that prolonged RL improves pass@$k$ over the base model on tasks where the base model has low pass@128. [[yang2026when]] finds certified crossovers only on a subset of models and only when truncation is controlled. The open problem is to turn these measures into evidence that separates the two explanations rather than describing the curves.

## What is known

The known results fall into four groups: empirical pass@$k$ comparisons after RLVR, a theory of fixed-reference binary-reward reweighting with a finite-sample resolution bound, paired inference for pass@$k$ differences, and a reliability-threshold decomposition of pass@$k$.

**RLVR and pass@$k$.** On mathematics, code and visual-reasoning benchmarks up to $k=1024$, RLVR improves small-$k$ performance while the base model catches up and surpasses it at large $k$:

![[RLVR models have lower pass at k than their base models at large k]]

A different RLVR recipe, with longer training and reference-policy resets, reports the opposite direction on tasks the base model initially struggles with:

![[Prolonged RL expands reasoning boundaries where the base model struggles]]

[[yue2025does]] reports narrower reasoning coverage after its RLVR training, while [[liu2025prolonged]] reports pass@128 gains on tasks where its base model initially struggles; the two compare different base checkpoints, RLVR recipes, task sets and sampling budgets. [[liu2025prolonged]] reports that the base model produces no verified solution on boxnet while the ProRL model solves it (Section 4.3); the zero-success bound below states what a finite number of samples without a verified success bounds about a fixed question's per-sample success probability.

**What reweighting can and cannot do.** For a fixed reference distribution and binary reward, the KL-regularized reward tilt has an exact form:

![[Fixed-reference binary-reward reweighting preserves correct support and pass at k]]

This is a statement about a fixed-reference tilt, not about arbitrary policy-gradient dynamics. It shows that reweighting alone preserves the exact support of correct completions and cannot lower expected pass@$k$; it can, however, make a correct completion cross a positive probability threshold and thereby change which tasks are counted at a stated resolution. The result holds only for a fixed reference distribution and its tilt ([[wu2025invisible]], Section F.1).

**What a finite sample can say about zero.** If a task yields no verified success, a finite budget still bounds its success probability:

![[Zero verified successes bound a question's success probability above]]

For example, zero successes in 8,192 samples gives a 95% upper bound of about $3.656\times 10^{-4}$ on the per-sample success probability. The bound is conditional on the decoding policy, verifier and prompt; it does not bound the probability of a strategy that the decoding policy never samples or that the verifier cannot recognize.

**Paired inference across budgets.** Treating prompts as the sampling unit gives a test of whether an RLVR model is worse than its base model at some budget:

![[Prompt-level multiplier bootstrap tests a pass at k dominance loss]]

Dominance rejection alone does not certify a crossover, because a model worse everywhere also rejects the null. A simultaneous band over budgets certifies an early gain followed by a later loss and locates the first-loss budget:

![[Simultaneous confidence bands certify a pass at k crossover]]

The procedure is asymptotic in the number of prompts at a fixed largest budget. It tests a population difference curve and depends on the evaluation protocol; in particular the per-response token limit can change the verdict on the same models and prompts:

![[The per-response token limit can create, mask or reverse a pass at k crossover]]

**Reliability thresholds.** Pass@$k$ confounds the probability of rare solutions with their reliability across tasks. Writing it as an average over thresholds separates the two:

![[Pass at k is a Beta-weighted average of reliability coverage]]

As the budget grows, the Beta weight concentrates near zero probability, so the large-$k$ limit of pass@$k$ is the fraction of tasks with nonzero per-sample success probability ([[dragoi2025beyond]], Remark 2).

## What a solution would have to show

A solution to the open problem would have to produce a procedure — or a theorem — that, from a finite number of samples, separates discovery from reweighting with stated error probabilities and states to which class of reweightings it is comparing.

1. **A precise operational definition.** The answer has to define the objects being compared. If the claim is about final-answer correctness, the objects are the supports of correct completions under the base and post-RL sampling distributions at a fixed decoding policy and verifier. If the claim is about reasoning strategies, the sources' final-answer verifiers cannot observe them, and the answer has to specify a measurable signature of a strategy or a process verifier. The definition has to say whether "new" is relative to a fixed base distribution, a base model plus a decoding budget, or the support reachable after any bounded amount of sampling.

2. **A finite-sample resolution and confidence statement.** For a task with no base successes in a stated number of samples, an answer must report an upper confidence bound on the base success probability at a chosen level, and a lower confidence bound on the post-RL success probability, and must show that the post-RL bound exceeds the base bound at the chosen resolution. Showing that the base model has zero successes at one budget and the post-RL model has some succeeds at another is not enough unless the budgets and confidence bounds are matched. Since many tasks and budgets are tested at once, the error probability has to be controlled simultaneously over budgets and tasks.

3. **An exclusion of reweighting, not only an observation of growth.** A positive post-RL success probability at a task where the base model has no observed successes is compatible with a small nonzero base probability. An answer must either exclude a class of reweightings — for example by testing whether a common-factor tilt can map the base distribution to the post-RL distribution — or state an explicit alternative class of changes that could produce the observed data. The fixed-reference tilt result shows what one such class predicts: exact support preservation and nondecreasing expected pass@$k$. An answer also has to say how it rules out changes of decoding or truncation that alter support without learning a new strategy.

4. **A paired, protocol-controlled design.** The comparison has to pair base and post-RL generations on the same prompts, use the same verifier and decoding protocol, and ensure the per-response token limit does not censor the base model disproportionately. It must report truncation rates and repeat the verdict across token limits, or fix a limit long enough that the truncation confound is bounded. It must also exclude training-set overlap when the claim is about tasks outside the training distribution.

5. **Evidence on tasks where the base model has no observed success.** The strongest empirical case for discovery is a task on which the base model has zero verified successes in the stated budget while the post-RL model does measurably better, together with the upper confidence bound on the base probability and a demonstration that the post-RL solution is a distinct reasoning path rather than a lucky guess. For example, [[liu2025prolonged]] reports that the base model exhibits no capability of solving the task boxnet while the ProRL model demonstrates a significant ability to solve it (Section 4.3).

6. **A scope and falsification condition.** The answer has to state the models, task distribution, decoding policy, verifier, sampling budgets and training setup for which the procedure is valid, and what observation would refute the claim. In particular, because the observations in [[yue2025does]] and [[liu2025prolonged]] disagree in direction across settings, an answer must explain whether the difference comes from discovery, from differences in coverage below the sampled resolution, or from differences in the evaluation protocol.

## Approaches tried

- **Repeated sampling up to large $k$.** [[yue2025does]] compares base and RLVR models by pass@$k$ up to $k=1024$ across mathematics, code and visual reasoning and reports that base models overtake RLVR models at large $k$. This measures the coverage of the base model at finite budgets and gives evidence that RLVR narrows rather than broadens the set of solvable problems in its settings. Its models and training pipelines are limited to those it can access ([[yue2025does]], Section 7).

- **Prolonged RL with reference-policy resets.** [[liu2025prolonged]] starts from DeepSeek-R1-Distill-Qwen-1.5B, trains for more than 2k steps on diverse verifiable tasks, and evaluates to 256 samples. It reports larger pass@128 gains where the base pass@128 is low, and reports solving an out-of-distribution task where the base model produces no verified solution. It quantifies the novelty of reasoning trajectories with a Creativity Index that measures the amount of overlap with a pretraining corpus (Section 1).

- **Empirical support dynamics and fixed-reference theory.** [[wu2025invisible]] defines question-level accessibility at a probability resolution, compares observed successes before and after RLVR at matched budgets, and derives the fixed-reference binary-reward tilt and the zero-success bound. The theory separates what reweighting can do from support changes, and the empirical support metrics make changes visible at a stated resolution. The theory holds for a fixed reference distribution (Section F.1), while empirical support is observed under a finite sampling budget and stated decoding protocol (Section 2.1), and the zero-success bound gives a finite upper confidence bound on a question's success probability (Section F.2).

- **Paired multiplier-bootstrap inference.** [[yang2026when]] models prompts as the sampling unit and gives a dominance test and simultaneous bands for the pass@$k$ difference curve, then applies them to public RLVR checkpoints and controlled training arms. It certifies crossovers on some 1.5B models at a 32k token limit and finds none on two 7B models, and it isolates the per-response token limit as a confound that can create, mask or reverse a crossover. The procedure certifies a property of the population difference within the measured budget window at a fixed token limit.

- **Reliability thresholds and the large-$k$ limit.** [[dragoi2025beyond]] defines Cover@tau as the fraction of tasks whose per-trial success probability reaches a threshold, proves that pass@$k$ is a Beta-weighted average of it, and notes that the large-$k$ limit is the fraction of tasks with nonzero per-trial success probability. It makes explicit that different $k$ weight different reliability thresholds. The experiments in the paper report that rankings change with the threshold on its tasks (Section 6).
