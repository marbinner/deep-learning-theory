---
type: result
summary: "A six-layer transformer decoder trained on WikiText-103 with the rarest 20% of tokens frozen at initialization keeps the isotropy measure of its tied embedding matrix at 0.739 instead of 0.293, with frequent-token perplexity unchanged."
rigor: empirical
provenance: published
source: "[[yu2022rare]]"
locator: "Section 3.2, Table 1"
assumes: ["[[Input embedding tied to the output classifier]]"]
unreported: [target, initialization, objective, algorithm, regime]
shows: ["[[Anisotropy of embeddings]]"]
architectures: ["[[Transformers]]"]
review: draft
---

A six-layer transformer decoder trained on WikiText-103 from scratch ties the input embedding and the output softmax weights ([[Input embedding tied to the output classifier]]), and its vocabulary is split by frequency into a frequent 30%, a medium 50% and a rare 20%. Training every embedding under the negative log-likelihood loss leaves the isotropy measure $\iota$ of the tied matrix at $0.293$; freezing the embeddings of the rare tokens at their initialization for the whole run raises it to $0.739$ and leaves the perplexity of the frequent tokens unchanged, $20.77$ against $20.78$. Whenever training of the rare embeddings begins, their measure falls steeply, followed by that of the frequent embeddings and a rise of the average cosine similarity between the two groups: the degeneration of the rare embeddings comes with the degeneration of all the rest.

```quote
Table 1 shows the comparison of the baseline model and the model with frozen rare tokens. We denote the baseline as "MLE" and the freezing method as "Freeze". Surprisingly, the PPL of frequent group tokens and overall $I(\textbf{W})$ improved by simply not training the rare token embeddings. Figure 2 illustrates the change in $I(\textbf{W})$ for the frequent and rare token embeddings, including the similarity between frequent and rare token embeddings at various freezing step settings. Whenever the rare token embeddings start to be trained, their $I(\textbf{W})$ decreases steeply, followed by decreasing $I(\textbf{W})$ of frequent embeddings and increasing similarities between the frequent and rare embeddings.
```

> [!notation]
> - $\mathbf{Em}$ — the tied embedding matrix of the model, whose rows are the token embeddings; the source writes it `W` in bold, and the wiki reserves $W$ for layer weights, so this note takes the matrix's letter from [[Embedding tying]].
> - $Z(a)$ — the partition function of the vocabulary in the direction of the unit vector $a$: the sum over the vocabulary of the exponential of the inner product of the row of $\mathbf{Em}$ with $a$; the source writes it `Z(a)`.
> - $a$ — a unit vector in the space of the embeddings, the direction at which the partition function $Z$ is evaluated.
> - $\iota$ — the isotropy of the embedding matrix: the smallest value of $Z(a)$ over the unit vectors divided by its largest, so $\iota$ is 1 when the rows of $\mathbf{Em}$ are equally spread over directions and falls as they crowd into a cone; the source writes it `I(W)`, and the wiki reserves $I$ for the identity, so this note gives the measure the letter $\iota$.

## Method

The model is a 6-layer transformer decoder trained on WikiText-103 from scratch with the configuration of the paper's Appendix B; the vocabulary is split by the frequency in the corpus into a frequent 30%, a medium 50% and a rare 20%. The measure of isotropy is $\iota$, the ratio of the minimum and the maximum over unit vectors of $Z(a)$, which is high when the rows are spread evenly over directions. The freezing experiment keeps the rare rows of the tied matrix at their initialization for the whole run, and variants unfreeze them after 7,000, 18,000 or 29,000 steps.

## Remarks

- The experiment is on one model architecture and one corpus; the paper's own summary of the setting is its Section 3.2 and Appendix B, and this note names no condition on the objective or the algorithm beyond what that section states.
- The source's measure `I(W)` is written $\iota$ here, the source's embedding matrix `W` is written $\mathbf{Em}$ as in [[Embedding tying]], and the source's unit vector `a` is written $a$; all three letters differ from the source's, and the numbers quoted above are the source's.
- The paper reads the result as showing that the rare embeddings degenerate first and draw the rest with them (its Section 3.1 visualizes this with SVD projections), and in Section 3.3 traces the degeneration to one part of the gradient of the negative log-likelihood: the part that pushes the rare embedding away from the hidden states whose targets are not rare. That analysis is the source of the paper's proposed method, adaptive gradient gating, which this page does not describe.
- $\iota$ is a spectral measure of the spread of the rows of the matrix, not the average cosine similarity of [[Contextualized word representations of BERT, ELMo and GPT-2 are anisotropic]]; both describe the same phenomenon, a set of vectors crowded into a cone, and the source uses them together.