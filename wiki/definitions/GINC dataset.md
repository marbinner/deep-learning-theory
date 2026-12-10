---
type: definition
kind: object
summary: A synthetic in-context learning dataset of 1000 pretraining documents from a uniform mixture of five hidden Markov model concepts, with about ten million tokens and a vocabulary of 50, 100 or 150 tokens.
axis: [data, target]
source: "[[xie2022explanation]]"
locator: "Appendix F.1"
review: draft
---

**GINC**, the Generative IN-Context learning dataset, is a synthetic dataset for studying in-context learning. Its pretraining distribution is a uniform mixture of hidden Markov models over a family of $5$ concepts, from which $1000$ pretraining documents of about ten million tokens in total are generated. Each hidden state is an entity and a property, the emissions read a shared memory matrix, and the concept is the property transition matrix. The dataset is built at vocabulary sizes $50$, $100$ and $150$. Prompts concatenate $0$ to $64$ training examples with example lengths in $\{3, 5, 8, 10\}$, generated from one concept of the mixture, and the target token is the most likely output under the prompt distribution, so that the intrinsic error is zero.

> [!notation]
> - $\mathcal{C}$ — the family of latent concepts of a pretraining distribution, each a hidden Markov model over tokens.

```quote
We construct the GINC dataset according to our theory (see Appendix F.1). For pretraining, we define a uniform mixture of HMMs over a family $\Theta$ of 5 concepts to generate 1000 pretraining documents with $\sim$10 million tokens total. For prompting, we generate prompts with 0 to 64 training examples and example lengths $k\in\{3,5,8,10\}$ (2500 prompts for each setting). The target token $y_{\text{test}}$ is taken to be the most likely output $\argmax_{y}p_{\text{prompt}}(y|x_{\text{test}})$ instead of sampling so that the intrinsic error is 0.
```

## Remarks

- The source writes the concept family as `Θ`; this wiki writes it $\mathcal{C}$, following [[Pretraining documents from a mixture of hidden Markov model concepts]].
- GINC is a finite dataset built from the mixture-of-concepts distribution; [[Pretraining documents from a mixture of hidden Markov model concepts]] is the distribution it instantiates, and [[Prompts from one concept of the mixture]] is the prompt distribution it uses.
- The target token is the most likely output under the prompt distribution rather than a sample from it, so that the intrinsic error of sampling is zero and the measured error is the model's.
