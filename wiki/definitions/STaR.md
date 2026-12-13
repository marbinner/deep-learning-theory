---
type: definition
kind: procedure
family: rl-algorithm
summary: "STaR, the self-taught reasoner: a bootstrapping loop that fine-tunes a language model on the question–rationale–answer pairs it generates itself that reach the correct answer."
axis: algorithm
source: "[[zelikman2022star]]"
locator: "Section 3, Algorithm 1"
approach: policy-gradient
on-policy: yes
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**STaR**, the **self-taught reasoner**, is a bootstrapping procedure that improves a language model's chain-of-thought reasoning by fine-tuning it on its own generations: starting from a pretrained model, a training set of question–answer pairs and a small prompt set of questions with rationales and answers, one outer iteration generates a rationale $\hat r_i$ and an answer $\hat y_i$ for every question $q_i$ from the current model, keeps only the pairs whose answer is correct, and fine-tunes the model on the kept pairs; the loop repeats with the fine-tuned model generating the next training set, and every new dataset restarts training from the original pretrained model to avoid overfitting ([[zelikman2022star]], Section 3.1). The source reads the loop as an approximation to the policy gradient of the expected indicator reward

$$J = \sum_{i} \mathbb{E}_{\hat r_i, \hat y_i \sim \mathbb{P}_\theta(\cdot \mid q_i)}\, \mathbf{1}\{\hat y_i = y_i\},$$

where $\mathbb{P}_\theta(\cdot \mid q)$ is the language model read as a policy that first samples a latent rationale and then the answer, and $\mathbf{1}\{\hat y_i = y_i\}$ is one when the sampled answer equals the label $y_i$ of the question; the indicator discards the gradient of every sampled rationale that does not reach the correct answer, which the source reads as the filtering of the kept pairs (Section 3.1, Equations (1) and (2)). Where the model answers a question wrongly, rationalization adds training signal where the model, given the correct answer as a hint in the prompt, generates a rationale that reaches it: the hint is then removed from the pair before it joins the training set, as if the model had come up with the rationale without the hint (Section 3.2, Algorithm 1 Line 6).

```quote
STaR can be seen as an approximation to an RL-style policy gradient objective. [...] Now, given the indicator reward function $\mathbbm{1}(\hat{y}=y)$, the total expected reward across the dataset is [...] where the gradient is obtained via the standard log-derivative trick for policy gradients. Note that the indicator function discards the gradient for all sampled rationales that do not lead to the correct answer $y_{i}$: this is the filtering process in STaR (Line 5). [...] Thus, STaR approximates $J$ by (1) greedily decoding samples of $(\hat{r}_{i}, \hat{y}_{i})$ to reduce variance of this estimate (at the cost of potentially biased exploration of rationales), and (2) taking multiple gradient steps on the same batch of data (similar to some policy gradient algorithms [25]).
```

> [!notation]
> - $q_i$ — the $i$-th question of the training set, with the small prompt set of questions, rationales and answers concatenated to it as a few-shot prompt.
> - $\hat r_i$ — the rationale generated for the question $q_i$; the label $y_i$ is the wiki's $y$ of the example $i$.
> - $\hat y_i$ — the answer generated with the rationale $\hat r_i$.
> - $J$ — the objective the source reads the loop as approximating: the total expected reward across the dataset, the sum over the questions of the expected indicator reward.

## Remarks

- The source writes the model as `M` and reads it as a discrete latent variable model whose answer probability sums, over rationales, the probability of the rationale times the probability of the answer given it, with the objective of Equations (1) and (2) written as an upper-case `J` of the model and the two datasets; this note writes the model as $\mathbb{P}_\theta(\cdot \mid q)$ and the objective $J$, since the parameters $\theta$ are what training changes, and the objective is the same sum over the dataset of the expected indicator. The source writes the indicator `\mathbbm{1}`; this note writes it $\mathbf{1}$, the wiki's spelling of the indicator.
- The source presents [[Expert iteration]] (ExIt) as "a reinforcement learning technique serving as an inspiration for our approach": ExIt loops self-play of an apprentice, imitation of a search expert and rebuilding of the expert, and STaR's filtering on the final answer "can be seen as expert feedback"; the two differ in that STaR has "a fixed 'expert'" and trains "no separate value function" (Section 2). The property `variant-of` is left empty: the source names Expert iteration as an inspiration, not as a parent algorithm this entry changes.
- The source reads the loop as an approximation to the policy gradient of Equations (1) and (2) with two deliberate departures: it greedily decodes the samples of $(\hat r_i, \hat y_i)$ "to reduce variance of this estimate (at the cost of potentially biased exploration of rationales)", and it takes multiple gradient steps on the same batch (Section 3.1). `approach: policy-gradient` records what the source names, an RL-style policy gradient objective. The other properties are this entry's reading of what the source describes, and the entry says so where the source does not: `value-function: no` and `world-model: no` because no value function and no environment model are trained (Section 2), and `trust-region: none` and `baseline: none` because the objective of Equations (1) and (2) keeps nothing close to the previous policy and subtracts nothing from the reward. `on-policy: yes` is this entry's reading of the fact that the generations come from the current model (Section 3.1); the source never calls the estimate on-policy, and it says rationalization could be framed as an off-policy estimate of the same objective, sampling from the hint-augmented model as a proposal distribution (Section 5). `action-space: discrete` is this entry's reading: the source calls the model a discrete latent variable model (Section 3.1) and says nothing about the action space.
- Rationalization (Section 3.2) is what the loop draws on when the model answers a question wrongly: the hint lets the model reason backwards, the pair enters the training set with the hint removed, and fine-tuning then runs on the combined dataset. The source reports that on GSM8K the use of rationalization does not substantially improve performance (Section 4.5), and that settings with a high level of chance performance — the paper's example is binary decisions, a task it does not run — yield many poor rationales that confound the approach, and that how to filter bad reasoning in them is an open problem (Section 6).
- The paper states that the loop needs few-shot performance above chance to start — "in order for the first iteration of STaR to succeed, few-shot performance must be above chance" (Section 6) — and reports that GPT-2 could not bootstrap from few-shot reasoning even on arithmetic; it leaves a thorough hyperparameter search to future work due to computational constraints (Section 4.1); its experiments run one base model, GPT-J 6B, on arithmetic, CommonsenseQA and GSM8K (Sections 4.1 to 4.5). The results it reports: 89.5% overall accuracy on multi-digit addition after 16 iterations against 76.3% for a baseline without rationales (Section 4.3), 72.5% on CommonsenseQA with rationalization against 60.0% for direct fine-tuning of the same model (Section 4.4, Table 1), and 10.7% on GSM8K having trained on 28.7% of the data against 5.8% for direct fine-tuning on all of it, reached after 36 iterations without rationalization and an additional 10 with rationalization, with the number of training steps capped at the 30th iteration because training was becoming prohibitively long (Section 4.5, Table 2).
- The source gives one algorithm, Algorithm 1, and says that without its blue lines it is STaR without rationalization (Section 3.2); this entry describes Algorithm 1, the version with rationalization. No figure of this wiki plots a STaR loop or its learning curves, and the learning curves of the paper (Figures 4 and 5) are not one of them, so the page shows no figure.
