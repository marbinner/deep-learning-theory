---
type: result
summary: "In both root classification and next-token prediction on a Zipf random hierarchy model, rare production rules need more data to learn and cannot be deduced from more frequent rules."
rigor: heuristic
provenance: published
source: "[[cagnetta2025learning]]"
locator: "Section 6, Conclusions"
assumes: ["[[Random hierarchy model with Zipf-distributed production rules]]", "[[The production rules at the bottom level have a Zipf distribution]]", "[[Each production rule is learned when its effect on correlations is detectable]]", "[[Large numbers of classes, synonyms and samples]]"]
independent-of: [architecture, initialization, objective, algorithm]
models: ["[[Random hierarchy model]]"]
about: ["[[Learning rare branches of a hierarchy]]"]
review: draft
---

In both root classification and next-token prediction on a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]], the source's analysis predicts that production rules leading to rare features require more training data to be learned and cannot be deduced from more frequent production rules. This follows from the sample complexity of a production rule being inversely proportional to its probability, $N_{k,r} \propto 1/\rho_r$, in [[A production rule of a Zipf random hierarchy model is resolved at a sample size proportional to its inverse probability|classification]] and [[In next-token prediction a production rule of a Zipf random hierarchy model is resolved at a sample size proportional to its inverse probability|next-token prediction]]. In next-token prediction the effect changes the asymptotic test loss, which depends on the Zipf distribution, but not the scaling exponent, which depends on the hierarchical structure.

```quote
In next-token prediction, as in classification, our analysis predicts that production rules leading to rare features require more data to be learnt and cannot be deduced from more frequent rules. Nevertheless, this effect only changes the asymptotic test loss $\mathcal{L}_{\infty}$ and not the scaling exponent describing how this limit is approached. The slow decay of the curve rather stems from the following effect: as the training set grows, correlations at increasingly longer distances become resolvable, enabling deep networks to progressively reconstruct deeper levels of the latent hierarchical structure in the data.
```

## Derivation

The conclusion is the interpretation of the two sample-complexity formulas: for classification, the sample complexity $N_{1,r}=v q^{D-1}/\rho_r$ of a bottom-level rule grows as the inverse of its probability, and a tuple of rank $r$ is not resolved until the sample exceeds it (Sections 4.1 and 4.2); for next-token prediction the same happens with $N_{k,r}$ containing the factor $1/\rho_r$ (Section 5.1). The source states that rare rules cannot be deduced from more frequent rules; the analysis supports this by deriving the learning curves with every rule entering through its own sample complexity, and the empirical curves on deep convolutional networks and transformers agree with those predictions.

## Remarks

- The statement is a heuristic conclusion of the source's analysis under [[Each production rule is learned when its effect on correlations is detectable|Assumption 3.1]], not a theorem that no procedure can transfer from frequent to rare rules.
- The source writes `\mathcal{L}_{\infty}` for the residual test cross-entropy; this note writes it in words.
- The source's conclusion does not give a condition under which learning common branches would reduce the data needed for rare ones; the absence of such transfer is what its analysis predicts in this model.
