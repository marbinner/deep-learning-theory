---
type: result
summary: In a ReLU autoencoder trained on WikiText bag-of-words data, correlated words improve the reconstruction of Beatles-related features in context while the ReLU and negative bias suppress false positives.
rigor: empirical
provenance: published
source: "[[prieto2026from]]"
locator: "Section 4 and Figure 5"
assumes: ["[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Bag-of-words superposition data]]", "[[Tied-weight autoencoder]]"]
unreported: [target, initialization, algorithm]
quantity: ["[[Per-feature coefficient of determination]]"]
models: ["[[Toy model of superposition]]"]
review: draft
---

In a tied-weight ReLU autoencoder trained on [[Bag-of-words superposition data|WikiText bag-of-words data]], the source compares how well a feature is reconstructed in isolation and in context. If interference were only harmful, reconstruction in the one-hot setting, where no other feature is active, would be best. Instead, for words associated with the Beatles, the source reports validation coefficients of determination above $0.5$ for Beatles-related words even though their one-hot coefficients of determination are near zero. For $81\%$ of validation samples containing the word Beatles, reconstruction with the other active context words is better than one-hot reconstruction. The source describes correlated words as supplying positive evidence for the target word, while the ReLU with negative bias suppresses false positives when similar contexts occur without the target. Thus constructive interference and interference filtering coexist in one model and contribute to the same features.

```quote
We observe exactly this phenomenon for words associated with The Beatles. These words are not frequent enough to occupy nearly independent dimensions, yet ‘Beatles’ and the surnames of the band members achieve validation $R^{2}$ values above $0.5$ while having near-zero one-hot $R^{2}$. Thus, interference from correlated words is not merely tolerated; it is beneficial. As shown in Figure 5 (middle), for 81% of validation samples containing ‘Beatles’, the contextual reconstruction is better than the one-hot reconstruction. Figure 5 (right) shows the mechanism more directly: correlated words provide positive evidence for the target word, while the ReLU and negative bias suppress false positives when similar contexts occur without the target. This is precisely the realistic setting in which constructive interference and interference filtering complement one another.
```

## Method

The source takes a trained tied-weight ReLU autoencoder on WikiText-BOWS ($V=10{,}000$, context size $20$), identifies the Beatles-related words and their validation samples, measures reconstruction coefficients of determination in context and in the one-hot setting, and compares the two sample by sample (Figure 5). It reports that Beatles-related words have validation coefficient of determination above $0.5$ while one-hot values are near zero, that context improves reconstruction on $81\%$ of validation samples containing Beatles, and plots the pre-activation contributions and ReLU filtering. The passage does not report the optimizer, initialization or latent width of this particular model.

## Remarks

- The source reports analogous examples for Christmas and for atmospheric terms such as mbar in Appendix C.
- The experiment shows that a feature's reconstruction can benefit from the simultaneous activation of other features in the learned model; it does not compare models trained on covariance-matched distributions with different three-way or higher-order co-activation statistics.
