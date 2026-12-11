---
type: definition
kind: object
family: loss
summary: "The loss with which a language model is trained to give a probability to each token of a sequence given the tokens before it: the negative log-likelihood of the next token."
axis: objective
source: "[[bachmann2024pitfalls]]"
locator: "Section 2, Equations (1) and (2)"
task: likelihood
proper-scoring-rule: yes
review: draft
---

**Next-token prediction** is the loss with which a language model is trained to give the conditional distribution of each token of a sequence given the tokens before it. For a sequence $s = (s_1, \dots, s_T)$ of tokens from a vocabulary $\mathcal{A}$, the model with parameters $\theta$ gives the probability $\mathbb{P}_\theta(s_i \mid s_{<i})$ to the $i$-th token given the first $i-1$ tokens. On a training corpus of $n$ sequences, the training objective is the average negative log-probability over the positions of each sequence, averaged over the corpus,

$$\mathcal{L}(\theta) = \frac{1}{n}\sum_{k=1}^{n}\frac{1}{T_k}\sum_{i \in [T_k]} -\log \mathbb{P}_\theta\bigl(s^{(k)}_i \mid s^{(k)}_{<i}\bigr),$$

which training minimizes. At each position the loss is the [[Cross-entropy loss|cross-entropy]] of the model's distribution over the vocabulary with the token that occurs; the model's probability of a whole sequence is defined as the product of its conditionals, analogously to the chain rule of probability, so the loss over a sequence is its negative log-likelihood per token.

```quote
Consider a next-token-predicting language model $\texttt{LM}_{\theta}$ (with parameters $\theta$) such that ${\texttt{LM}}_{\theta}(\hat{s}_{i}=s_{i};\bm{s}_{<i})$ is the probability that the model assigns to the $i$th output $\hat{s}_{i}$ taking the value $s_{i}$, given as input the sequence $\bm{s}_{<i}$. Note that the next-token predictor only defines the probability for a single future token given an input, but not the joint probability of multiple future tokens. This joint probability is axiomatically defined analagous to the chain rule of probability:

$${\texttt{LM}}_{\theta}(\hat{\bm{r}}=\bm{r}\;;\bm{p})\coloneq\prod_{i=1}^{L_{\texttt{resp}}}{\texttt{LM}}_{\theta}\left(\hat{r}_{i}={r}_{i};\bm{p},\bm{r}_{<i}\right)$$
```

> [!notation]
> - $\mathcal{A}$ — the vocabulary: the finite set of tokens.
> - $s$ — a sequence of tokens, $s = (s_1, \dots, s_T)$; $s_{<i}$ is its first $i-1$ tokens and $s_i$ its $i$-th token.
> - $T$ — the number of tokens in a sequence; $s^{(k)}$ is the $k$-th sequence of the training corpus and $T_k$ its length.

## Remarks

- The source writes the training objective as a maximization of the expected sum of next-token log-probabilities, `J_next-token`, over pairs of a prefix and a response; this note writes the sample version over a corpus of sequences, as the negative of the average. The inner average and the source's sum differ by the factor $T_k$, and the source assumes sequences of fixed length (Section 2). The source's symbols are `p`, `r`, `L_resp` and `LM_θ`, and it writes the set of tokens `V`; this note writes the vocabulary $\mathcal{A}$.
- The source separates training-time next-token prediction, in which the model reads the ground-truth tokens before the one it predicts, from inference-time next-token prediction, in which it reads its own (Section 2, Definitions 1 and 2). [[Teacher-forced next-token objective]] is the training-time objective on prefix-response pairs.
- Each position is a classification over the vocabulary, so the per-token loss is a [[Proper scoring rule|proper scoring rule]]: its expectation is smallest when the model's conditional is the true conditional distribution ([[lakshminarayanan2017simple]], Section 2.2).
