---
type: definition
kind: procedure
family: rl-algorithm
summary: "STaR: fine-tuning on the model's own rationales that reach correct answers."
axis: algorithm
source: "[[zelikman2022star]]"
locator: "Section 3, Algorithm 1"
approach: policy-gradient
on-policy: true
value-function: false
world-model: false
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Self-taught reasoner** (STaR) is a procedure that bootstraps a language model's chain-of-thought reasoning from the model's own generations: given a pretrained model, a training set of question–answer pairs, and a small prompt set of a few questions with their rationales and answers, one iteration of the procedure samples a rationale and an answer for every question from the current model, keeps only the rationales whose answer is correct, and fine-tunes the model on the kept pairs (Sections 3.1, Algorithm 1). The kept rationales are exactly the generations that the indicator reward passes: with $x_i$ the $i$-th question and label, $\hat r_i$ the rationale sampled for it, $\hat y_i$ the answer sampled with that rationale, $\mathbb{P}(\cdot \mid \theta)$ the language model read as a policy that samples a rationale and then an answer for a question, and $\mathbf{1}$ the indicator of an event, the objective that one iteration approximates is

$$J(\theta) = \sum_{i} \mathbb{E}_{\hat r_i, \hat y_i \sim \mathbb{P}(\cdot \mid x_i, \theta)}\, \mathbf{1}(\hat y_i = y_i),$$

whose gradient the source takes by the log-derivative trick, so that only generations with the correct final answer receive a gradient and the rest are discarded (Section 3.1, Equations (1) and (2)). Every new dataset restarts training from the original pretrained model rather than continuing from the last fine-tuned one, to avoid overfitting, and the loop repeats until performance plateaus (Section 3.1). With few-shot performance already above chance, rationalization extends the data: for a question the model answers wrong, the correct answer is given to the model as a hint, the model is asked for a rationale that reaches it, and the hint is removed from the pair before it enters the training set (Section 3.2).

```quote
STaR can be seen as an approximation to an RL-style policy gradient objective. [...] Given the indicator reward function $\mathbbm{1}(\hat{y}=y)$, the total expected reward across the dataset is [...] where the gradient is obtained via the standard log-derivative trick for policy gradients. [...] Thus, STaR approximates $J$ by (1) greedily decoding samples of $(\hat{r}_{i}, \hat{y}_{i})$ to reduce variance of this estimate (at the cost of potentially biased exploration of rationales), and (2) taking multiple gradient steps on the same batch of data (similar to some policy gradient algorithms [25]).
```

> [!notation]
> - $\hat r_i$ — the rationale sampled for the question $x_i$.
> - $\mathbf{1}(\hat y_i = y_i)$ — the indicator reward: one when the sampled answer $\hat y_i$ equals the label $y_i$, and zero otherwise.
> - $J(\theta)$ — the total expected reward across the dataset that one iteration of the procedure approximates.

## Remarks

- The source writes the model as `M`, reads it as a discrete latent variable model that first samples a latent rationale and then the answer, with the probability of an answer the sum over rationales of the probability of the rationale times the probability of the answer given it, and writes its objective as `J` of the model and the two datasets in upper case; this note writes the model as $\mathbb{P}(\cdot \mid x, \theta)$ and the objective $J(\theta)$, since the parameters $\theta$ are what training changes. The source writes the indicator `\mathbbm{1}(\hat{y}=y)`; this note writes it $\mathbf{1}(\hat y_i = y_i)$, the wiki's spelling of the indicator.
- The procedure fixes the algorithm part of the setup: it changes the model's parameters by fine-tuning on sampled text, and the data it fine-tunes on is the model's own generations, filtered to the correct ones. The source presents [[Expert iteration]] as "a reinforcement learning technique serving as an inspiration" for STaR, and the two differ in that no separate expert is trained: "we have a fixed 'expert' and do not train a separate value function" (Sections 2, 3.1).
- The source reads the loop as an approximation to the policy gradient of Equations (1) and (2) with two deliberate departures: it greedily decodes the samples instead of drawing them, "to reduce variance of this estimate (at the cost of potentially biased exploration of rationales)", and it takes multiple gradient steps on one batch (Section 3.1). The properties record the objective, not the approximation: `approach: policy-gradient` because the source names it an RL-style policy gradient objective, `on-policy: true` because the samples come from the current model $\mathbb{P}_\theta$, `value-function: false` and `world-model: false` because no value function and no environment model are trained, `trust-region: none` and `baseline: none` because the objective has no trust region and no baseline against the reward, and `action-space: discrete` because the action is a token sequence from the model's discrete vocabulary.
- Rationalization (Section 3.2) is what the loop draws on when the base model answers a question wrongly: the correct answer is given as a hint, the model is asked to generate the rationale that reaches it, and the hint is removed from the pair before it joins the training data. The paper reports that on GSM8K the use of rationalization does not substantially improve performance (Section 4.5), and that in settings with a high level of chance performance, such as binary decisions, many poor rationales confound the approach, which the paper leaves as an open problem (Section 5).
- In the experiments the base model is GPT-J 6B and the loop needs few-shot performance above chance to start: the paper reports that GPT-2 could not bootstrap from few-shot reasoning even on arithmetic, and that settings with a high level of chance performance yield many poor rationales that confound the approach (Sections 4.1, 5). The results it reports: 89.5% overall accuracy on multi-digit addition after 16 iterations against 76.3% for a baseline without rationales (Section 4.3), 72.5% on CommonsenseQA with rationalization against 60.0% for direct fine-tuning of the same model (Section 4.4, Table 1), and 10.7% on GSM8K having trained on 28.7% of the data against 5.8% for direct fine-tuning on all of it (Section 4.5, Table 2).
- The property `variant-of` is left empty: the source names Expert iteration as an inspiration and notes that filtering on the final answer "can be seen as expert feedback", without naming a parent algorithm (Section 2).
- No figure of this wiki plots a self-taught reasoner loop or its learning curves, and the learning curves of the paper (Figures 4 and 5) are not one of them, so the page shows no figure.