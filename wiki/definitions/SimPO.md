---
type: definition
kind: procedure
family: rl-algorithm
summary: "An offline preference optimization algorithm that fits a language model to preference pairs with the length-normalized average log probability of each response as its implicit reward and a target reward margin, with no reference model."
axis: algorithm
source: "[[meng2024simpo]]"
locator: "Section 2.3, Eq. (6)"
approach: preference-optimization
on-policy: no
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**SimPO** is an offline preference optimization algorithm for language models: it trains on a fixed set of pairs of responses to the same prompt, ordered by which of the two a preference annotator preferred — in the source's own runs, by a reward model: llm-blender/PairRM in its instruct setup and RLHFlow/ArmoRM-Llama3-8B-v0.1 in its Gemma-2 setup (Section 3, Appendix J) — by a classification loss and nothing else, with no reward model fitted, no value function learned, no reference model kept and nothing sampled from the policy during the optimization itself (the source regenerates the responses of its instruct setups with the SFT model before training, which it says makes the setup closer to on-policy, Section 3). With $x$ a prompt, $\rho_w$ and $\rho_l$ the preferred and the dispreferred response of one pair, $\mathbb{P}_\theta$ the probability that the policy with parameters $\theta$ gives to a response, $|\rho|$ the number of tokens of a response $\rho$, $\sigma$ the logistic function $\sigma(t) = (1 + \mathrm{e}^{-t})^{-1}$, $\beta$ a positive constant and $\gamma$ a positive target reward margin, the parameters minimize

$$\mathcal{L}(\theta) = -\,\mathbb{E}_{(x, \rho_w, \rho_l) \sim \mathcal{D}} \left[ \log \sigma \left( \frac{\beta}{|\rho_w|} \log \mathbb{P}_\theta(\rho_w \mid x) - \frac{\beta}{|\rho_l|} \log \mathbb{P}_\theta(\rho_l \mid x) - \gamma \right) \right].$$

The argument of $\sigma$ is the difference of two length-normalized rewards minus the margin $\gamma$. The source reads each term $\frac{\beta}{|\rho|} \log \mathbb{P}_\theta(\rho \mid x)$ as the implicit reward $r_\theta(x, \rho) = \frac{\beta}{|\rho|} \sum_{i=1}^{|\rho|} \log \mathbb{P}_\theta(\rho_i \mid x, \rho_{<i})$ of the response, the average token log probability of the response under the policy, scaled by $\beta$: normalizing by the length removes the length bias the source identifies in the summed log probability used as a reward — longer sequences tend to have lower summed log probability, so optimizing that sum as a reward forces the model to inflate the probabilities of longer sequences when the preferred response is the longer one, which the source says increases the risk of degeneration, and its experiments report that removing the length normalization results in a bias toward generating longer but lower-quality sequences (Section 2.2, which points to Section 4.4) — and dropping the reference model of [[Direct preference optimization]] removes the mismatch the source identifies between the reward optimized in training and the average log likelihood that guides generation. The margin enters the Bradley–Terry model of preferences as $p(\rho_w \succ \rho_l \mid x) = \sigma(\rho_\theta(x, \rho_w) - \rho_\theta(x, \rho_l) - \gamma)$, so that the reward of the preferred response is asked to exceed that of the dispreferred one by at least $\gamma$; the source calls the margin a target reward margin, and reports on AlpacaEval 2 that the win rate first increases and then decreases with the margin, so that generation quality is not set by the margin alone (Section 4.3, Figure 3(a); Section 2.3 points there). The dataset $\mathcal{D}$ is a set of preference triples $(x, \rho_w, \rho_l)$ fixed before training: the source calls the algorithm offline, and in its instruction-tuned setups regenerates five responses per prompt with the supervised fine-tuning model, from which a reward model takes the highest-scoring and the lowest-scoring one as the two responses of a pair (Section 3).

> [!notation]
> - $\rho$ — a response: a sequence of tokens the policy is asked to score; $\rho_i$ is its token $i$, $\rho_{<i}$ its tokens before $i$, and $|\rho|$ its number of tokens.
> - $r_\theta$ — the implicit reward of a response: its average token log probability under the policy, scaled by $\beta$.
> - $\beta$ — the positive constant that scales the implicit reward, and with it the difference of the rewards of the two responses of a pair.
> - $\gamma$ — the positive target reward margin: the amount by which the reward of the preferred response must exceed that of the dispreferred one.

```quote
SimPO consists of two major components: (1) a length-normalized reward, calculated as the average log probability of all tokens in a response using the policy model, and (2) a target reward margin to ensure the reward difference between winning and losing responses exceeds this margin. [...] Additionally, we introduce a target reward margin term, $\gamma>0$, to the Bradley-Terry objective to ensure that the reward for the winning response, $r(x,y_{w})$, exceeds the reward for the losing response, $r(x,y_{l})$, by at least $\gamma$: [...] In summary, SimPO employs an implicit reward formulation that directly aligns with the generation metric, eliminating the need for a reference model. Additionally, it introduces a target reward margin $\gamma$ to help separating the winning and losing responses.
```

## Remarks

- The source writes the policy as `π_θ`, the average log-likelihood as `p_θ(y|x)`, the implicit reward as `r_SimPO(x,y)`, the logistic function as `σ` and the loss as `L_{SimPO}(π_θ)`; this note writes the policy as $\mathbb{P}_\theta$, because $\pi$ is the wiki's circle constant, and the reward as $r_\theta(x, \rho)$. The coefficient `β` and the margin `γ` keep their letters; `β` is a coefficient of the reward here, which the source describes as a constant that controls the scaling of the reward difference (Section 2.2), and the note does not compare it with the `β` of any KL-regularized objective.
- The objective above is Equation (6) of the source, obtained by plugging its Equation (4), the length-normalized reward, into its Equation (5), the Bradley–Terry model with the target margin. Its gradient (Appendix F) is the expectation over the dataset of the weight $\sigma\bigl(\frac{\beta}{|\rho_l|} \log \mathbb{P}_\theta(\rho_l \mid x) - \frac{\beta}{|\rho_w|} \log \mathbb{P}_\theta(\rho_w \mid x) + \gamma\bigr)$, which does not involve a reference model, times the difference of the length-normalized gradients of the log probability of the dispreferred and of the preferred response, and the whole expectation is multiplied by $\beta$, the factor Equation (7) writes as $-\beta$ outside it.
- SimPO has no KL regularization against the reference model, and so no trust region; the source reports that on the winning responses of a held-out set, in its Mistral-base runs, the KL divergence of the policy from the reference model stayed reasonably small (Section 4.4, Figure 5(a)), and warns that in principle the method could reward-hack without such regularization (Section 4.4).
- The source trains with the Adam optimizer, a batch size of 128, one epoch, a cosine learning rate schedule with 10% warmup steps and a maximum sequence length of 2048 (Appendix B); it searches $\beta$ in $[2.0, 2.5]$ and $\gamma$ in $[0.3, 0.5, 1.0, 1.2, 1.4, 1.6]$ (Table 7), and picks per setup from these (Table 8). These are the values of its experiments, not part of the definition.
- The source does not say which entry of this family SimPO changes; it presents SimPO and [[Direct preference optimization]] as differing in their reward formulation (Figure 1) and, in its gradient analysis, also in the length normalization of their gradients (Appendix F). The one variant it compares is IPO, a reference-based objective with a target reward margin, which it reports as less effective than SimPO (Section 4.1); the wiki plans IPO as [[Identity preference optimization]] and has not written it, and no note of it exists, so `variant-of` is left out.
