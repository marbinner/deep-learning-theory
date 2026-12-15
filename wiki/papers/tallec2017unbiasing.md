---
type: paper
title: "Unbiasing Truncated Backpropagation Through Time"
authors: ["Corentin Tallec", "Yann Ollivier"]
year: 2017
venue: "arXiv preprint"
arxiv: "1705.08209"
summary: Introduces ARTBP, an unbiased gradient estimator for recurrent networks that draws random truncation lengths with compensation factors, and shows fixed truncated backpropagation through time can diverge.
review: draft
---

## What it shows

- **Fixed truncation is biased and can diverge** (Abstract, Sections 1 and 6.1): truncated backpropagation through time (truncated BPTT) keeps the hidden state across subsequences but drops the backward term every fixed number of steps, which favors short-term dependencies and biases the gradient; on a synthetic "influence balancing" task with $p + n = 23$ agents, where the influence of agent $k$ reaches the leftmost agent only after $k$ steps and the negative long-term influence surpasses the positive short-term one, truncated BPTT diverges at the truncation lengths 10 and 100 and finally converges at 200, while the unbiased estimator converges reliably on the five random runs the paper plots.
- **Unbiasedness through random truncation** (Proposition 1): Anticipated Reweighted Truncated Backpropagation (ARTBP) samples the truncation points from probabilities `c_t`, multiplies the carried-back error by `1/(1 - c_t)` at every non-truncated step, and the resulting gradient estimate has, on average over the truncations, the gradient of the full loss; the proof is backward induction on the backpropagation equation (Section 8).
- **A memory/variance tradeoff** (Section 4): with a constant truncation probability the accumulated compensation factors grow exponentially inside a subsequence; the paper's choice makes the subsequence lengths have a polynomial tail and the compensation factors grow polynomially, which stays bounded when the dynamics has geometrically decaying memory.
- **Slight gain on real data** (Section 6.1, character-level Penn Treebank): an LSTM trained with ARTBP reaches 1.40 bits per character against 1.43 for truncated BPTT, while the paper notes it could not reproduce the reported state of the art even with truncated BPTT.

## Limits

- The unbiasedness is over the random truncation points only: at a fixed parameter the estimator is unbiased, but it is stochastic. On the deterministic influence-balancing task the paper says the stochastic estimator cannot converge faster than $O(t^{-1/2})$, while a deterministic scheme that does converge does so geometrically like $O(\mathrm{e}^{-\lambda t})$, and it notes that the difference would disappear with noisy targets or a noisy system (Section 6.1).
- The experiments are one synthetic task and one character-level language model with an LSTM; the Penn Treebank run uses neither subsequence shuffling nor gradient clipping, which the paper notes would break unbiasedness, and reaches a test error above the reported state of the art (Section 6.1).
- The paper states that truncated BPTT "ill-balances temporal dependencies and estimates the overall gradient with a wrong sign" in its failure cases, but the direction of the bias of fixed truncated BPTT is not stated as a theorem.

> [!notation]
> - $c_t$ — the probability that the source's ARTBP draws a truncation between step $t$ and $t+1$; the source writes it `c_{t}`.
> - $C$ — the source's fixed truncation length, written $L$ there; the wiki reserves $L$ for the depth of a network, so this note follows [[Truncated backpropagation through time]] and writes it $C$.