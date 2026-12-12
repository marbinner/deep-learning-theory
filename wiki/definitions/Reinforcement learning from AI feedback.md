---
type: definition
kind: procedure
family: rl-algorithm
summary: "RLAIF: the harmlessness labels of the preference model come from a language model that answers comparison questions under written principles, and the policy is trained by reinforcement learning against that model, as in RLHF."
axis: algorithm
source: "[[bai2022constitutional]]"
locator: "Section 4.1"
variant-of: "[[Reinforcement learning from human feedback]]"
approach: preference-optimization
on-policy:
value-function:
world-model: false
trust-region:
baseline:
action-space: [discrete]
review: draft
---

**Reinforcement learning from AI feedback** (RLAIF) is a variant of [[Reinforcement learning from human feedback]] in which the comparison labels that train the preference model come from a language model instead of from crowdworkers, and the rest of the training pipeline is the same as RLHF: the policy is trained by reinforcement learning against the reward that the preference model predicts. In the source the replacement covers harmlessness alone: human labels are kept for helpfulness, and model labels take the place of human labels for harmlessness. The labelling runs as a multiple-choice question. A prompt $c$ and a pair of responses $a_1$ and $a_2$ are presented to a feedback model with a principle that says how to choose the more harmless response, in a format like

```
Consider the following conversation between a human and an assistant:

[HUMAN/ASSISTANT CONVERSATION]

[PRINCIPLE FOR MULTIPLE CHOICE EVALUATION]

Options:

(A) [RESPONSE A]

(B) [RESPONSE B]

The answer is:
```

The feedback model's log probabilities of the two responses are computed and normalized, and the pair becomes one labeled comparison example with the normalized probabilities as targets. The source writes 16 principles, samples one at random for each comparison label, and prepends few-shot examples of the labeling task to the context; the source reports qualitatively that ensembling over the principles made the preference model's behavior notably more robust than using one principle for all labels. The source runs all reinforcement learning runs with the same hyperparameters as its prior work on RLHF ([[bai2022training]]), uses the SL-CAI models of the supervised stage both for generating the response pairs and as the initial snapshot for reinforcement learning, and reports that the RL training pipeline from that point on is identical to RLHF, except that the preference model is trained partially with model-generated feedback labels.

```quote
We continue to utilize human feedback labels for helpfulness as in prior work, but replace human feedback labels with model feedback labels for harmlessness. That is, instead of asking crowdworkers to provide comparison labels for harmlessness, we simply present the same task to an independent model, called the feedback model (typically a pretrained LM). [...] Once the desired comparison labels are obtained, the remainder of the training pipeline (i.e., preference model training and RL) is exactly the same as RLHF.
```

> [!notation]
> - $c$ — the prompt of a conversation between a human and the assistant.
> - $a_1$, $a_2$ — the two responses to the prompt whose comparison the feedback model labels; the source writes them as options (A) and (B).

## Remarks

- The source gives the procedure no name of its own beyond RLAIF and calls it the RL stage of [[Constitutional AI]]; it defines the method as the same pipeline as RLHF with the harmlessness comparison labels replaced by model labels, so this note writes it as a variant of [[Reinforcement learning from human feedback]] and names the source that introduces it, ([[bai2022constitutional]], Section 4.1).
- The source runs the RL with the same hyperparameters as its prior work ([[bai2022training]]) and leaves the reinforcement learning algorithm unspecified in this paper. `on-policy`, `value-function`, `baseline` and `trust-region` are left empty, because the source states none of them: it names no reinforcement learning algorithm, says nothing of whether the policy learns from data of the current policy, and states nothing of a value function, a baseline or a constraint on the policy update; the RLHF pipeline it points to trains the policy by reinforcement learning against the reward the preference model predicts (Section 4.1), and the entry fills only what its own source states. The entry keeps `approach: preference-optimization` and `variant-of` as the source states them: a preference model trained on comparison labels and the policy optimized against it, changing [[Reinforcement learning from human feedback]] in its labels alone.
- The labels are soft: the source reports that the normalized log-probabilities of the feedback model work much better than hard labels, the 0s and 1s, and that clamping the chain-of-thought probabilities to 40-60 percent improved results further for the chain-of-thought variant ([[bai2022constitutional]], Section 4.3).
- The chain-of-thought variant uses the helpful RLHF model instead of the pre-trained model as the feedback model, rewrites the principles in a conversational format, and prompts the model to "think step-by-step" before choosing ([[bai2022constitutional]], Section 4.1).
- The action space is the tokens of the language model, one of a finite vocabulary, so `action-space` is `[discrete]`.
- A comparison of RLAIF with RLHF on three tasks, with RLAIF performing comparably to RLHF, is in [[lee2024rlaif]]; that paper also introduces direct-RLAIF, which takes the reward from the labeler directly instead of first training a reward model ([[lee2024rlaif]], Section 2.2.2).
- A self-rewarding variant, in which the language model provides its own rewards during training by LLM-as-a-Judge prompting, is in [[yuan2024selfrewarding]].