---
type: result
summary: If pretraining documents are generated from a mixture of latent concepts and each prompt comes from one concept, the in-context predictor converges to the posterior predictive distribution and is optimal as the number of examples grows.
rigor: proved
kind: theorem
provenance: published
source: "[[xie2022explanation]]"
locator: "Theorem 1, Condition 1"
assumes: ["[[Pretraining documents from a mixture of hidden Markov model concepts]]", "[[Prompts from one concept of the mixture]]", "[[Prompt concept is well specified and the prompt has positive probability]]", "[[The prompt has positive probability under the prompt concept]]", "[[The prompt concept is distinguishable from every other concept of the family]]", "[[The in-context predictor is the pretraining distribution conditioned on the prompt]]", "[[The number of prompt examples grows without bound]]", "[[Each prompt example has a fixed length]]"]
uses: ["[[In-context learning (definition)]]"]
quantity: ["[[Zero-one risk]]"]
about: ["[[In-context learning]]"]
independent-of: [initialization, objective]
review: draft
---

Assume that each pretraining document is generated from a latent concept $c$ drawn from a prior over a family of concepts, where a concept is a hidden Markov model over tokens ([[pretraining documents from a mixture of hidden Markov model concepts]]). A prompt consists of $n$ examples that share a prompt concept $c^\star$, followed by a query input $x_{\text{query}}$ ([[prompts from one concept of the mixture]]). Assume also that the prompt concept is well specified and the prompt has positive probability under it, and that the delimiter and regularity assumptions of their Section 2.1 (Assumptions 1–5) hold ([[prompt concept is well specified and the prompt has positive probability]]). The model fits the pretraining distribution exactly, and the in-context predictor is the most likely next token under the pretraining distribution conditioned on the prompt ([[the in-context predictor is the pretraining distribution conditioned on the prompt]]). The prompt concept is *distinguishable*: for every other concept $c$, the Kullback–Leibler divergence that the tokens of an example give about $c^\star$ against $c$ is larger than the error from the mismatch between the prompt distribution and the pretraining distribution ([[the prompt concept is distinguishable from every other concept of the family]]).

Then, as the number of examples $n \to \infty$ ([[the number of prompt examples grows without bound]]),

$$\arg\max_{y} \mathbb{P}\left(y \mid P\right) \to \arg\max_{y} \mathbb{P}\left(y \mid x_{\text{query}}\right),$$

where the right-hand probability is under the prompt distribution. The in-context predictor therefore attains the optimal 0-1 risk.

```quote
#### Theorem 1 . Assume the assumptions in Section 2.1 hold. If Condition 1 holds, then as $n\rightarrow\infty$ the prediction according to the pretraining distribution is [...] Thus, the in-context predictor $f_{n}$ achieves the optimal 0-1 risk: [...]
```

## Proof

Theorem 1 of [[xie2022explanation]], with the assumptions of their Section 2.1 and their Condition 1. The proof writes the prediction as a posterior over concepts, shows that under distinguishability the likelihood ratio of every concept other than $c^\star$ decays exponentially in the number of examples, and applies their Lemma 1 to identify the remaining term with the prompt distribution (their Section 3 and Appendix D).

## Remarks

- The theorem is about the distribution that a model fitting the pretraining data reproduces. It is not a statement about the weights of a trained transformer, and it names no architecture: it holds for any model whose conditional distribution is the pretraining distribution's, which the source's simulations approximate with a Transformer and an LSTM.
- The predictor is the argmax of a conditional distribution, not a minimizer of a training objective: there are no parameters to initialize and no objective to optimize, so the result holds whatever one would choose for the initialization and the objective. The 0-1 risk is the quantity the conclusion is measured in, not an objective the predictor minimizes.
- The source writes the latent concept as `θ`; this note calls it $c$, because $\theta$ is the trainable parameters of a network.
- When distinguishability fails, the paper proves that the excess 0-1 risk decreases as the length of each example grows, roughly as the inverse of that length (their Theorems 2 and 3).
