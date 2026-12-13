---
type: definition
kind: procedure
family: rl-algorithm
summary: "Rejection sampling fine-tuning (RFT): fine-tuning a language model on the outputs it samples itself for the training questions and that pass a check of the answer, with no reward model."
axis: algorithm
source: "[[yuan2023scaling]]"
locator: "Section 3.3, Appendix A.3"
approach: policy-gradient
on-policy: no
value-function: no
world-model: no
trust-region: none
baseline: none
action-space: discrete
review: draft
---

**Rejection sampling fine-tuning** (RFT) fine-tunes a language model on its own outputs that pass a check: for each question of a supervised fine-tuning dataset the model samples candidate reasoning paths, the check keeps those whose answer is correct, and the parameters are updated by maximum likelihood on the ones it keeps. With $q$ a question drawn from the questions of the supervised fine-tuning set, $c$ a completion of $q$ sampled from the model $\mathbb{P}_{\theta}$ at the parameters $\theta$ it starts from, $\lvert c \rvert$ its length in tokens, and $\mathbf{1}\{\cdot\}$ the indicator that the answer in $c$ is correct, the objective is

$$\mathcal{J}(\theta) = \mathbb{E}_{q}\ \mathbb{E}_{c \sim \mathbb{P}_{\theta}(\cdot \mid q)} \left[ \mathbf{1}\{c \text{ correct}\} \, \frac{1}{\lvert c \rvert} \sum_{t=1}^{\lvert c \rvert} \log \mathbb{P}_\theta(c_t \mid q, c_{<t}) \right],$$

a weighted maximum-likelihood fit whose weight is one for a correct completion and zero for a wrong one. In the source's experiments the model, itself obtained by [[Fine-tuning (definition)|supervised fine-tuning]], samples 100 candidate reasoning paths and answers for each question of the supervised set at a temperature of $0.7$; paths whose answer is wrong, or whose calculations are wrong under evaluation in Python, are removed, and for each distinct list of equations one path is kept, so that the samples stay diverse. The procedure itself leaves the number of paths per question as the count `k` it writes; the value 100 is the count the source's experiments use. In the source the kept paths are added to the supervised dataset and the pre-trained model is fine-tuned on the augmented dataset; the other source of the catalogue fine-tunes the SFT model that sampled instead (see the remark below). The source of record states no objective for the procedure and no reinforcement-learning form (Section 3.3); [[shao2024deepseekmath]] writes the update as the gradient of an expected log-likelihood whose samples come from the SFT model, the model it fine-tunes, with the indicator itself as the gradient coefficient (Equations 8-10, Appendix A.1.2; Section 5.2.1). The catalogue's `on-policy: no` and `baseline: none` are this note's reading of what the two sources describe.

```quote
To augment more data samples for improving model performances without any human effort, we propose to apply Rejection sampling Fine-Tuning (RFT). [...] RFT uses supervised models to generate and collect correct reasoning paths as augmented fine-tuning datasets. [...] The SFT model $\pi$ obtains the ability to perform zero-shot chain-of-thought reasoning, and we use $\pi$ to generate more correct reasoning paths $r_{ij}$ to supply the training dataset. [...] For each $q_{i}$, we generate $k$ candidate reasoning paths and answers $r,a$ with a temperature of 0.7 following (Cobbe et al., 2021). We first filter out reasoning paths with wrong answers $a\neq a_{i}$ or wrong calculations based on Python evaluation. [...] We define $\mathcal{D}^{\prime}_{\pi}=\mathcal{D}\cup\{q_{i},r_{ij},a_{i}\}_{i,j}$ as the augmented dataset. We fine-tune $\mathcal{D}^{\prime}$ on pre-trained LLM $\rho$ to $\pi_{\text{RFT}}$ as RFT, and we detail how we apply RFT in Appendix A.3.
```

> [!notation]
> - $q$ — a question: a prompt from the training set.
> - $c$ — the completion of a question: a sequence of tokens; $c_t$ is its $t$-th token and $c_{<t}$ the tokens before it.
> - $\mathcal{J}$ — the objective of the procedure: the expected length-normalized log-likelihood of the completions that pass the check, which training maximizes.

## Remarks

- The source samples `k` candidate reasoning paths per question, writes the sampling model as `π`, the questions of the supervised fine-tuning dataset as `q_i`, the candidate reasoning paths as `r_ij`, their answers as `a`, the augmented dataset as `D'_π` and the pre-trained model it fine-tunes as `ρ`; this note writes the policy as $\mathbb{P}_\theta$, because $\pi$ is the wiki's circle constant, an output as $c$, because `r` and `a` are the reinforcement and the action elsewhere in the catalogue, and leaves the sampling count `k` as the count it is.
- The source fine-tunes the pre-trained model it writes `ρ` on the augmented dataset, and its experiments fine-tune the pre-trained LLaMA and LLaMA-2 models, not the SFT model that sampled ([[yuan2023scaling]], Section 3.3, Appendix A.3). The objective above is written for sampling from the model that training starts from; the source does not say whether the two are the same model, and the remark records the ambiguity rather than resolve it.
- The source keeps several correct paths per question, one for each distinct list of equations, and its own experiments sample 100 paths per question at a temperature of $0.7$ (Section 3.3, Appendix A.3).
- [[shao2024deepseekmath]] (Section 5.2.1, Table 10, Appendix A.1.2) writes the same procedure as an expected gradient whose data source is the questions of the supervised fine-tuning dataset with the outputs sampled from the SFT model, whose reward function is a rule — whether the answer is correct or not — and whose gradient coefficient is the indicator that the answer of the output is correct, which is the weight of the objective above; in that paradigm the procedure is a direct policy gradient with a binary reward and no baseline. Its online variant samples the outputs from the real-time policy model instead of from the SFT model, which makes the procedure on-policy (Section 5.2.1, Appendix A.1.3); this entry is the offline one the source of record defines.
- The catalogue values follow what the two sources state of the procedure, and where neither states them directly, this note's reading of what the sources describe, recorded in the remarks. It learns no value function and no model of the environment, and it keeps no constraint on how far the parameters move from where they start, so `value-function: no`, `world-model: no` and `trust-region: none`. The update adds no likelihood-ratio weight and subtracts nothing from the likelihood of a kept sample, so `baseline: none`. The unit a sample is kept or dropped by is the completion the model generates, and both sources write the procedure over completions and not over tokens, which is why `action-space: discrete` ([[shao2024deepseekmath]], Table 10 and Equations 8-10; [[yuan2023scaling]], Section 3.3). `on-policy: no` records that the offline procedure learns from samples of the model it starts from; the offline/online division and the online variant that samples from the real-time policy are stated by [[shao2024deepseekmath]] (Section 5.2.1, Appendix A.1.3), and this entry is the offline one the source of record defines.
- `approach: policy-gradient` records that the update is the gradient of the expected log-likelihood of the samples the policy draws, each weighted by the indicator of a correct answer, in the reading of [[shao2024deepseekmath]]; the source of record describes the procedure as filtering sampled reasoning paths and fine-tuning on them, and states no reinforcement-learning form. The weight of a kept sample is the same for every sample it keeps, so the procedure neither reinforces nor penalizes in proportion to a reward.