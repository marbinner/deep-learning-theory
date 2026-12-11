---
type: result
summary: "A two-layer attention-only transformer trained on Markov chain sequence data passes through a uniform, a unigram and a bigram stage, with a rapid loss drop when the bigram solution takes over."
rigor: empirical
provenance: published
source: "[[edelman2024evolution]]"
locator: "Section 3.1, Figures 1 and 3"
assumes: ["[[Markov chain sequence data (definition)]]", "[[Uniform Dirichlet transition prior]]", "[[Cross-entropy loss]]", "[[AdamW]]"]
shows: ["[[In-context bigram prediction (definition)]]"]
about: ["[[In-context learning]]"]
models: ["[[Markov chain sequence data]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization]
review: draft
---

Train a two-layer attention-only transformer on [[Markov chain sequence data (definition)|Markov chain sequence data]] with the [[Uniform Dirichlet transition prior|uniform Dirichlet transition prior]], sequences of length $100$, cross-entropy loss and AdamW, as in the source. During training, the model's next-token distribution passes through three stages: first it is close to uniform, then it comes close to the unigram strategy, and finally it comes close to the bigram strategy. The test loss drops quickly to the level of the unigram strategy, stays on a long plateau with only slight improvement, and then drops again to near the Bayes-optimal loss of the bigram strategy. The KL divergence between the model and the unigram strategy is the smaller of the two during the plateau, and the divergence to the bigram strategy takes over at the second drop. A one-layer attention-only transformer does not make the transition: even when trained eight times longer, it does not improve notably beyond the unigram strategy.

```quote
As can be seen in Figure 3, all the models converge near the Bayesian optimal solution, suggesting that they learn to implement the bigram strategy. Curiously, however, the learning seems to be happening in stages; there is an initial rapid drop and the model quickly finds a better than random solution. Afterwards, there is a long period of only slight improvement before a second rapid drop brings the model close to the Bayes optimal loss. We observe that training a 1-layer transformer fails to undergo a phase transition or converge to the right solution - see Figure 13.
```

## Method

Empirical. The source trains attention-only transformers of the form of Eq. (4) with two layers, hidden dimension $16$, sequence length $100$, AdamW with learning rate $3\times 10^{-5}$ and batch size $64$, under the uniform Dirichlet transition prior (Section 2.1 and Appendix B). The source does not fix the number of states for this experiment: it says that it primarily considers two or three states and that the results extend to more (Section 2.1 and Figure 9). The test loss is the KL divergence from the true next-token distribution, and the two baselines are the unigram and bigram predictors of Section 2.2. Figure 3 compares the transformer with a minimal model of Eq. (8); the transformer's curves are the ones this note reports. The paper reports ten runs with seeds $0$ to $9$; the training dynamics are consistent across them, although the exact positions of the phase transitions differ (Figure 8).

The one-layer failure is shown in Figure 13, for transformers with or without MLPs and with absolute or relative positional encodings, trained eight times longer than the two-layer models.

## Remarks

- The result is an observation on small transformers, not a theorem. The theoretical account in the source is for the minimal model, and its conditions are not the transformer's.
- The three stages are read from two measurements: the test loss against the two baselines, and the KL divergence between the model's output and each baseline. The source says the transition corresponds to the formation of a statistical induction head, with the first layer attending to the previous token and the second to earlier positions that followed the current token (Section 3.1 and Figure 2).
- The source states that the exact position of the phase transitions varies from run to run.