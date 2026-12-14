---
type: definition
kind: procedure
family: rl-algorithm
aliases: [DPO]
summary: "A training procedure that fits a language model to preference pairs by a cross-entropy loss on the log ratio of the policy's probability to the reference model's, with no reward model and no sampling during training."
axis: algorithm
source: "[[rafailov2023direct]]"
locator: "Section 4, Eq. (7)"
approach: preference-optimization
on-policy: no
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Direct preference optimization** trains a language model on a fixed set of pairs of responses to the same prompt, labelled with which of the two a labeler preferred, by a classification loss and nothing else: no reward model is fitted, no value function is learned, and nothing is sampled from the model during training. With $x$ a prompt, $y$ a response, the two responses of one pair written $y_w$ and $y_l$ for the preferred and the dispreferred one, $\mathbb{P}_\theta$ the probability that the policy with parameters $\theta$ gives to a response, $\mathbb{P}_{\mathrm{ref}}$ a fixed reference model, $c$ a positive coefficient and $\sigma$ the logistic function $\sigma(t) = (1 + \mathrm{e}^{-t})^{-1}$, the parameters minimize

$$\mathcal{L}(\theta) = -\,\mathbb{E}_{(x, y_w, y_l) \sim \mathcal{D}} \left[ \log \sigma \left( c \log \frac{\mathbb{P}_\theta(y_w \mid x)}{\mathbb{P}_{\mathrm{ref}}(y_w \mid x)} - c \log \frac{\mathbb{P}_\theta(y_l \mid x)}{\mathbb{P}_{\mathrm{ref}}(y_l \mid x)} \right) \right].$$

The argument of $\sigma$ is $c$ times the difference of the two log ratios, and the source reads the two log ratios as the implicit reward $\hat r_\theta(x, y_w) = c \log \frac{\mathbb{P}_\theta(y_w \mid x)}{\mathbb{P}_{\mathrm{ref}}(y_w \mid x)}$ that the policy defines together with the reference model. The source writes the loss as a maximum likelihood objective for the policy, which under the Bradley–Terry model of preferences is the negative logarithm of the probability it gives to the preferred response of a pair, and its introduction calls it a binary cross-entropy objective. The responses and the prompt are read as the label $y$ and the input $x$ of an example, a response being the whole completion rather than one token of it, and the dataset $\mathcal{D}$ is a set of $n$ preference pairs $(x_i, y_{w,i}, y_{l,i})$, the source writing the number of pairs with a letter this note does not use. The source derives the loss from the objective that [[Reinforcement learning from human feedback]] maximizes, the expected reward of the policy under its own distribution minus $c$ times its Kullback–Leibler divergence from the reference model ([[rafailov2023direct]], Eq. (3)): by Eq. (4) of the source the policy that maximizes it is the reference model times $\exp(\hat r_\theta(x, y_w)/c)$ divided by a partition function, so a reward determines its optimal policy and that policy determines the reward up to a function of the prompt; substituting the reward it gives into the Bradley–Terry model of preferences cancels the partition function and leaves a loss in the policy alone.

> [!notation]
> - $c$ — the coefficient the source writes as its KL coefficient: the weight the Kullback–Leibler divergence of the policy from the reference model enters with in the objective the loss comes from, and the factor of the log ratio of the two policies in the implicit reward.
> - $u$ — the argument of $\sigma$: the difference of the two log ratios, times $c$. The source gives this argument the same letter in Appendix A.4 with the two log ratios in the other order.
> - $\hat r_\theta$ — the reward that the policy and the reference model define together.

```quote
In this paper we introduce a new parameterization of the reward model in RLHF that enables extraction of the corresponding optimal policy in closed form, allowing us to solve the standard RLHF problem with only a simple classification loss. The resulting algorithm, which we call Direct Preference Optimization (DPO), is stable, performant, and computationally lightweight, eliminating the need for sampling from the LM during fine-tuning or performing significant hyperparameter tuning. [...] Fortunately, the Bradley-Terry model depends only on the difference of rewards between two completions [...] the partition function cancels, and we can express the human preference probability in terms of only the optimal policy $\pi^{*}$ and reference policy $\pi_{\text{ref}}$. [...] Now that we have the probability of human preference data in terms of the optimal policy rather than the reward model, we can formulate a maximum likelihood objective for a parametrized policy $\pi_{\theta}$.
```

## Remarks

- The source writes the policy as `π_θ`, the reference model as `π_ref`, the logistic function as `σ` and the loss as `L_{DPO}(π_θ; π_ref)`; this note writes the policy as $\mathbb{P}_\theta$ and the reference model as $\mathbb{P}_{\mathrm{ref}}$, because $\pi$ is the wiki's circle constant, and the loss as $\mathcal{L}(\theta)$. The source writes the coefficient of the KL divergence with a Greek letter this note does not use, and this note writes it $c$, because that letter is taken on every page that declares it. Equation (7) of the source writes the argument of the logistic function out with no letter of its own; in Appendix A.4 it gives that argument the letter `u` with the dispreferred log ratio first, the negative of the argument of this note's formula, which carries no letter of its own either.
- The reference model is a second copy of the policy and is not updated: the source sets it to the supervised fine-tuning model wherever one is available, and otherwise fits it first by maximizing the likelihood of the preferred completions, in order to limit the shift between the distribution the pairs were sampled from and the reference model the loss uses (Section 4).
- The dataset is collected once, before training, and the training runs on those pairs alone: the source's pipeline samples the pairs $y_1, y_2$ from the reference model for every prompt and has them labelled, while its experiments use public preference datasets whose pairs were sampled from the supervised fine-tuning model or from another model (Section 4, Section 6). This is what the property `on-policy` leaves out: nothing is sampled from the language model during fine-tuning.
- The preference model the loss assumes is Bradley–Terry, which gives the probability that a labeler prefers one of two responses as a logistic function of the difference of their rewards; the source derives the same objective under the more general Plackett–Luce model of rankings over $K$ responses (Appendix A.3). Read with the wiki's [[Logistic loss]], the argument of the logistic function of the loss is minus the margin of the two responses under the implicit reward; the source makes no such comparison, and the margin of that note comes from another paper.
- The gradient of the loss is minus $c$ times the expectation over the dataset of the weight $\sigma(\hat r_\theta(x, y_l) - \hat r_\theta(x, y_w))$ times the difference of the gradients of the log probability of the preferred and of the dispreferred response; the weight is largest when the implicit reward gives the dispreferred response the higher reward, that is when it orders the pair wrongly (Section 4, and the gradient of Appendix A.4). The source reports that a version of the method without this weight can cause the language model to degenerate, and points to Appendix Table 3 for it (Section 4); the caption of that table calls its samples those of the [[Unlikelihood loss]] baseline, which the source says fails to generate meaningful responses for more complex problems such as summarization and dialogue (Appendix C.3).
- In the experiments the source fine-tunes with RMSprop, a batch size of 64, a coefficient of $0.1$ except $0.5$ for summarization, and a learning rate of $10^{-6}$ warmed up linearly over 150 steps (Appendix B).
