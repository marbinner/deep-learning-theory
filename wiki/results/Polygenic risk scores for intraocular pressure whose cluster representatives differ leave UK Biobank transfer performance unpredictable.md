---
type: result
summary: "Among 1,000 linear polygenic risk scores differing only in which variant represents each correlated cluster, training-domain accuracy is nearly identical but transfer to a non-British test population varies widely."
rigor: empirical
provenance: published
source: "[[damour2020underspecification]]"
locator: "Section 3.3, Figure 3 and Appendix D.2"
assumes: []
architectures: []
shows: ["[[Underspecification]]"]
unreported: [initialization, objective, regime]
models: ["[[Linear regression]]"]
review: draft
---

A polygenic risk score is a weighted sum of an individual's genotypes at variants associated with a phenotype, the weights coming from a genome-wide association study; because many associated variants are in linkage disequilibrium, a standard pipeline clusters them and keeps one representative per cluster. The source builds 1,000 such scores for intraocular pressure from UK Biobank data — one set of 129 cluster representatives per score, 999 of them drawn uniformly at random and the first the index variants chosen by PLINK — and fits a linear regression on demographics and the 129 features, with the penalty chosen by cross-validation. Every score attains comparable performance on the British training and evaluation sets, but on a "non-British" evaluation set of 14,898 individuals left out of training the variation is far wider, the standard heuristic fares no better than the rest of the ensemble, and performance on the two test sets is only weakly associated (Spearman $\rho = 0.135$, 95% CI $0.070$–$0.20$, Figure 3; Appendix D.2 separately reports `r` $= 0.131$).

```quote
Importantly, because of the high correlation of features within clusters, the choice of cluster representative leaves the iid risk of the predictor largely unchanged. Thus, distinct PRS predictors that incorporate different cluster representatives can be treated as members of the risk-minimizing set $\mathcal{F}^{*}$. However, this choice has strong consequences for model generalization. [...] The three plots on the left side of Figure 3 confirm that each predictor with distinct features attains comparable performance in the training set and iid test set, with the standard heuristic (red dots) slightly outperforming random representative selection. However, on the shifted “non-British” test data, we see far wider variation in performance, and the standard heuristic fares no better than the rest of the ensemble. [...] Thus, because the model is underspecified, this PRS training pipeline cannot reliably return a predictor that transfers as required between populations, despite some models in $\mathcal{F}^{*}$ having acceptable transfer performance.
```

> [!notation]
> - $\rho$ — the Spearman rank correlation between the normalized mean squared errors of the same set of genomic features in the two evaluation sets.

## Method

Empirical. The source runs a genome-wide association study of intraocular pressure on UK Biobank data, identifying 4,054 variants over 16 chromosomes, partitions them into 129 clusters with PLINK's clumping command (correlation-squared threshold $0.5$, 250 kb clumping radius), and creates 1,000 feature sets of one variant per cluster: the first is PLINK's index-variant set, the other 999 sample one variant per cluster uniformly at random. Individuals whose z-scored distance from the coordinate-wise median of self-reported British individuals is no greater than 4, in the top 10 principal components of genetic variation, are classified British, and the rest non-British; 91,971 British individuals are split 82,309/9,662 into training and evaluation, and 14,898 non-British individuals are used only for evaluation. Each feature set is scored by a linear regression on demographics and the 129 features, with the $L_2$ penalty chosen by 10-fold cross-validation; the metric is the normalized mean squared error (Appendix D.2).

## Remarks

- The model using the original index variants outperforms the other choices on the British evaluation set but not on the non-British one: the cluster representatives chosen in the training domain are not always the best outside the British ancestry group (Appendix D.2).
- The source reads the low correlation between the two evaluation sets as meaning the pipeline cannot reliably return a predictor that transfers as required between populations, even though some members of the risk-minimizing set transfer acceptably (Section 3.3).
- The wiki has no note of the UK Biobank cohort, of intraocular pressure, or of linkage disequilibrium; the note therefore records no data condition, and the target is a continuous phenotype, not a classification.