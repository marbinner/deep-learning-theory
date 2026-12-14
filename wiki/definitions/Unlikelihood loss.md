---
type: definition
kind: object
family: loss
aliases: [unlikelihood, unlikelihood training, UL]
summary: "The penalty that a language model's training adds to the negative log-likelihood of the next token, so as to decrease the probability the model gives to tokens that should not be generated."
axis: objective
source: "[[welleck2020neural]]"
locator: "Section 5.1, Equations (3) and (4)"
task: likelihood
proper-scoring-rule:
review: draft
---

The **unlikelihood loss** is the penalty that [[Next-token prediction (definition)|next-token prediction]] training of a language model carries along with the negative log-likelihood of the token that occurs, so as to decrease the probability that the model gives to tokens that should not be generated. Let a sequence $s = (s_1, \dots, s_T)$ be tokens of a vocabulary $\mathcal{A}$, let the model with parameters $\theta$ give the probability $\mathbb{P}_\theta(c \mid s_{<t})$ to a token $c$ at position $t$ given the tokens before it, and let $\mathcal{C}_t$ be a set of tokens of $\mathcal{A}$, called the *negative candidates*. The loss at position $t$ is the sum over the candidates of the negative log-probability that the model does **not** give each of them,

$$\ell_{\mathrm{UL}}(\theta) = -\sum_{c \in \mathcal{C}_t} \log\bigl(1 - \mathbb{P}_\theta(c \mid s_{<t})\bigr),$$

which decreases as $\mathbb{P}_\theta(c \mid s_{<t})$ decreases for every candidate. Added to the negative log-likelihood of the token that occurs, weighted by $\alpha$, it is the token-level objective that training minimizes,

$$\mathcal{L}_{\mathrm{UL}}(\theta) = \alpha\, \ell_{\mathrm{UL}}(\theta) - \log \mathbb{P}_\theta(s_t \mid s_{<t}),$$

and the source takes the candidates to be the tokens of the sequence before position $t$, $\mathcal{C}_t = \{s_1, \dots, s_{t-1}\} \setminus \{s_t\}$, so that the penalty is tied to repetition and to frequent tokens and needs no further supervision.

```quote
The key idea behind unlikelihood training is decreasing the model’s probability of certain tokens, called negative candidates. Given a sequence $(x_{1},\ldots,x_{T})$ and a set of negative candidate tokens $\mathcal{C}^{t}=\{c_{1},\ldots,c_{m}\}$, where each $c_{j}\in\mathcal{V}$, we define the unlikelihood loss for step $t$ as: [...] The loss decreases as $p_{\theta}(c|x_{<t})$ decreases. [...] token-level unlikelihood objective which augments each time-step of maximum likelihood training:
```

> [!notation]
> - $s$ — a sequence of tokens, $s = (s_1, \dots, s_T)$; $s_{<t}$ is its first $t-1$ tokens and $s_t$ its $t$-th token.
> - $\mathcal{C}_t$ — the negative candidates at position $t$: the tokens of the vocabulary that the penalty is put on.
> - $c$ — one of the negative candidates: a token of the vocabulary on which the penalty is put.
> - $\ell_{\mathrm{UL}}$ — the unlikelihood loss at one position, as a function of the parameters.
> - $\mathcal{L}_{\mathrm{UL}}$ — the token-level objective: the unlikelihood loss weighted by $\alpha$, plus the negative log-likelihood of the token that occurs.
> - $\alpha$ — the weight of the unlikelihood loss against the likelihood term.

## Remarks

- The source writes the sequence as `x`, the step as `t`, the probability as `p_{\theta}`, the candidate set as `\mathcal{C}^{t}`, the loss as `\mathcal{L}_{\text{UL}}^{t}` and the token-level objective as `\mathcal{L}_{\text{UL-token}}^{t}`; this note writes the sequence $s$ and the two losses $\ell_{\mathrm{UL}}$ and $\mathcal{L}_{\mathrm{UL}}$, because the wiki's $\ell$ alone is the loss of one example and its $\mathcal{L}$ the training objective, and it keeps $t$ for the position, which the wiki reads as training time and this note reads as the position in a training sequence.
- The source states the loss for one step of one sequence and says nothing about averaging it over a corpus; this note states the loss at one position, and the wiki's $\mathcal{L}(\theta)$ is its average over a training sample.
- The source states two further objectives that carry the same loss. The sequence-level one decodes a continuation from a prefix drawn from the data and at each step takes as its candidate the token of a repeating n-gram of that continuation (Section 5.2, Equations (7) and (8)); the experiments take the prefix to be fifty tokens and the continuation a hundred (Section 6). It is applied by fine-tuning, mixing its updates with the updates of the token-level loss. Both variants are named `\mathcal{L}_{\text{UL-seq}}` and `\mathcal{L}_{\text{UL-token+seq}}`, and neither is a separate entry of the catalogue.
- The gradient of the token-level objective at the input of the softmax differs from the likelihood gradient by a vector that depends on $\alpha$ and on the probability of the negative candidate, so the penalty raises the probability of the true token by an amount that grows with it and lowers that of the candidate (Section 5.1, Equation (6), derived in Appendix A). The derivation is for one candidate and one step; Appendix A extends it to several candidates by a weight $\alpha_c$ proportional to the number of them.
- The source sets the candidate set at the token level to the tokens of the previous context without the token that occurs, and says this makes incorrect repeats and frequent tokens less likely; at the sequence level it reports a second rule, one that penalizes a random subset of the generated tokens, which it tried and which it reports as under-performing the repeating-n-gram candidates (Section 5.2, footnote 11, and Appendix D, Equation (23)).
- The family property `task` is `likelihood`: the source states the loss as a term added to the maximum-likelihood objective of next-token prediction, and its own experiments measure perplexity and next-token accuracy beside the repetition metrics.
- The family property `proper-scoring-rule` is left empty: the source says nothing about whether the expectation of this loss is smallest at the true distribution. The loss is stated against a set of tokens that training chooses, and the source compares it with the likelihood term rather than with a scoring rule.
