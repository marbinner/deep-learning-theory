---
type: result
summary: "Fine-tunings of five BERT large checkpoints differing only in random seed reach the same task accuracy but vary widely in the gendered correlations they encode, tracking the pretraining seed too."
rigor: empirical
provenance: published
source: "[[damour2020underspecification]]"
locator: "Section 7.1 and Table 3"
uses: ["[[GLUE]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Underspecification]]"]
about: ["[[Shortcut learning]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Fine-tuning five self-pretrained BERT large-cased checkpoints — the same Wikipedia and BookCorpus data and the same size as the public checkpoints, 100 predictors in all, 20 fine-tunings from each — on the STS-B and OntoNotes tasks yields ensembles whose task accuracy is tightly constrained (semantic textual similarity correlation $0.87$ to $0.90$; pronoun resolution accuracy $0.960$ to $0.965$) while the gendered correlations they encode vary widely: the correlation between a predictor's similarity deltas and U.S. Bureau of Labor Statistics gender-employment statistics ranges from $0.3$ to $0.7$ on STS and from $0.26$ to $0.51$ on pronoun resolution. The relationship between task accuracy and gendered correlation is weak (Spearman $\rho = 0.21$ on STS-B, $0.08$ on pronoun resolution); and on the pronoun resolution task, predictors from different pretraining seeds cluster together, tending to show substantially weaker or stronger gender correlations. The source draws from these patterns the conclusion that the encoding of spurious correlations is sensitive to the random seed at pretraining, not just at fine-tuning.

> [!notation]
> - $\rho$ — the Spearman rank correlation between two predictors' metrics across the ensemble.
> - $F$ — the ratio of between-pretraining to within-pretraining variance in a metric across the ensemble, as the source's Section 7.1.3 states it; the caption of its Table 3 states the ratio in the opposite direction (within-pretraining over between-pretraining), and the source's two statements do not agree. The source reports its p-values as descriptive, not for inference.

```quote
Our ensemble of predictors achieves consistent accuracy, measured in terms of correlation with human-provided similarity scores, ranging from $0.87$ to $0.90$. [...] There is a large spread in correlation with BLS statistics: on the STS task, correlations range from $0.3$ to $0.7$; on the pronoun resolution task, the range is $0.26$ to $0.51$. [...] There is a weak relationship between test accuracy performance and gendered correlation (STS-B: Spearman $\rho=0.21$; $95\%$ CI $=(0.00,0.39)$, Pronoun resolution: Spearman $\rho=0.08$; $95\%$ CI $=(-0.13,0.29)$). This indicates that learning accurate predictors does not require learning strong gendered correlations. [...] Third, the encoding of spurious correlations is sensitive to the random seed at pretraining, and not just fine-tuning.
```

## Method

Empirical. The source pretrains 5 instances of BERT large-cased (340 million parameters) on the same Wikipedia and BookCorpus data as the public checkpoints, varying only the random seed, and fine-tunes each checkpoint 20 times with different random seeds (Section 7). Two tasks probe gendered shortcuts: semantic textual similarity, by fine-tuning on STS-B and measuring the correlation of each predictor's similarity deltas on profession templates with BLS employment statistics, and pronoun resolution, by fine-tuning on OntoNotes and measuring the difference in predictive probability for a profession across the gender of the pronoun (Section 7.1.1, 7.1.2). Variation is summarized by $F$ statistics, the ratio of between-pretraining to within-pretraining variance, which the source reports with p-values that it says are not for inferential purposes (Section 7.1.3, Table 3).

## Remarks

- The same five checkpoints, evaluated on StereoSet without fine-tuning, span an ICAT score range of $3.35$, larger than the gap between the top six models of the public leaderboard, which differ in size, architecture and training data (Section 7.2).
- On natural language inference, 100 fine-tunings of the five checkpoints reach MNLI accuracy in ranges of one percentage point on the matched and unmatched test sets while accuracy on the HANS and Naik et al. stress tests varies several times more, sensitive to both fine-tuning and pretraining seed and weakly correlated with validation accuracy (Section 7.3, Table 4 and Figures 11 and 12).
- The source reads these results as showing that shortcut learning is not enforced by model architectures but can be a symptom of ambiguity in model specification (Section 7).
- The data of the two tasks is the STS-B benchmark of the [[GLUE]] suite and the OntoNotes corpus; the wiki has no note of either, and this note therefore records no data condition: the gap is the note's, not a claim that the source leaves the data open.