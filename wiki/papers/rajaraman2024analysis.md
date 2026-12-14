---
type: paper
title: "Toward a Theory of Tokenization in LLMs"
authors: ["Nived Rajaraman", "Jiantao Jiao", "Kannan Ramchandran"]
year: 2024
venue: "Advances in Neural Information Processing Systems 37 (NeurIPS 2024), under the title \"An Analysis of Tokenization: Transformers under Markov Data\""
arxiv: "2404.08335"
doi: "10.52202/079017-1999"
summary: "Analyzes tokenization for next-token prediction on Markov sources: a unigram model over tokens of a well-chosen dictionary is near-optimal, and compression tokenizers such as LZW and a sequential BPE achieve this."
review: draft
---

## What it shows

- On Markov data over characters, the optimal likelihood model achieves cross-entropy loss equal to the entropy rate of the source, while every unigram model over characters is lower-bounded by $m$ times the entropy of the stationary distribution, and the ratio of the unigram lower bound to the entropy rate is unbounded for the switching Markov chains as the switching probabilities approach $0$ or $1$ (Theorem 2.1, Example 2.2).
- On a Markov source whose every transition has probability at least $\delta > 0$ (Assumption 4.2), there exists a dictionary of at most $\mathrm{D}$ tokens whose best unigram model achieves within a factor $\frac{1}{1-\varepsilon}$ of the optimal cross-entropy loss, with $\varepsilon = \log(1/\delta)/0.99\log(\mathrm{D})$, and the dictionary can be learnt from $\widetilde{O}_\delta(\mathrm{D})$ characters (Theorem 4.1).

> [!notation]
> - $\delta$ — the smallest transition probability of the Markov source.
> - $\mathrm{D}$ — the budget on the number of tokens of the dictionary; the source writes it `d`.
> - $\varepsilon$ — the factor by which the best unigram model over the tokens exceeds the optimal cross-entropy loss.
- The LZW tokenizer, trained on a dataset of length at most $\mathrm{D}$, attains this near-optimal guarantee with high probability (Theorem 4.5), and a sequential, sample-splitting variant of BPE trained on $\Theta(\mathrm{D}^2)$ characters attains it up to a factor of $2$ (Theorem 4.7, Algorithm 1).
- Neither algorithm learns an explicit unigram likelihood model while constructing its dictionary, yet both attain the guarantees of Theorems 4.5 and 4.7, which is what the paper means by performing as well as tokenizers jointly optimized with a likelihood model (Section 4, after Theorem 4.1).
- On the order-2 switching Markov process with both switching probabilities equal to $0.8$, a character-level transformer fails to improve its test loss beyond the best unigram model on the training data within the training budget, while a transformer trained on the output of a BPE tokenizer with a dictionary of size 10 approaches the optimal bound, with up to $70\times$ fewer parameters (Figure 2); the paper reports that the character-level model is stuck at the loss of the stationary unigram model, and that the transformer under tokenization learns an in-context unigram model over tokens (Sections 2.1 and 3).

## Limits

- The theorems are about unigram likelihood models over tokens trained optimally, with cross-entropy measured on fresh sequences; the paper states that its results do not establish guarantees for transformers and instead concern a different finite-sample estimator of the optimal unigram model, leaving the learning trajectory of transformers to future research (Section 5.1).
- The positive results assume every transition of the source has probability at least $\delta$ (Assumption 4.2); dropping this assumption is Conjecture 1.
- The switching-process experiments are figures, not tables; their hyperparameter grids are reported in Appendix F (Table 3).
- The data is a Markov source over characters, not natural text; the paper discusses the interaction between dictionary and encoder and generalization of tokenizers only in appendices.