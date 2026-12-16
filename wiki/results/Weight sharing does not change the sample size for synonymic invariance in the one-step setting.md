---
type: result
summary: In the one-step calculation on a single patch of a random hierarchy model, averaging over all patches with shared filters reduces signal and sampling noise by the same factor, leaving the sample size for synonymic invariance unchanged.
rigor: heuristic
provenance: published
source: "[[cagnetta2023how]]"
locator: "Section III.3, subsection Including all patches via weight sharing"
assumes: ["[[Random hierarchy model (definition)]]", "[[One-step mean-field setup of the random hierarchy model]]", "[[Large numbers of classes, synonyms and samples]]", "[[Cross-entropy loss]]", "[[Gradient descent (definition)]]"]
quantity: ["[[Synonymic sensitivity]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
about: ["[[Random hierarchy model]]", "[[Inductive bias of convolution]]"]
review: draft
---

Let the task be a [[Random hierarchy model (definition)]] with $C$ classes, branching factor $s$, $q$ synonyms per feature and depth $D$, and let each example provide one $s$-feature patch. In the one-step setting of [[cagnetta2023how]], a [[Two-layer network (definition)|two-layer network]] reads one patch and is trained by one step of [[Gradient descent (definition)|gradient descent]] on the [[Cross-entropy loss|cross-entropy loss]] under the [[One-step mean-field setup of the random hierarchy model|one-step mean-field setup]] and the [[Large numbers of classes, synonyms and samples|large-numbers limit]]. The empirical frequencies of patches in each class are noisy estimates of frequencies that are invariant under exchanges of level-$1$ synonyms, and the characteristic sample size $P_{\star}$ at which the signal between synonyms exceeds the sampling noise is $P_{\star} \simeq C q^D$ in the one-step analysis. Replacing the single-patch network by a one-hidden-layer convolutional network with filter size $s$ and nonoverlapping patches averages the empirical frequencies over the $s^{D-1}$ patches of each input. That average reduces both the signal and the sampling noise by the same factor $\sqrt{s^{D-1}}$, so the characteristic sample size $P_{\star}$ is unchanged: weight sharing across patches does not affect the sample size required for synonymic invariance in this setting.

> [!notation]
> - $P_{\star}$ — the characteristic sample size for synonymic invariance: the number of examples at which the empirical frequencies of a patch distinguish its synonyms; the source writes it `P_c`.

```quote
Let us remark that one can easily extend the one-step setting to include the information from all the input patches, for instance by replacing the network in Eq. (11) with a one-hidden-layer convolutional network with filter size $s$ and nonoverlapping patches. Consequently, the empirical occurrences on the right-hand side of Subsection III.3 would be replaced with average occurrences over the patches. However, this average results in a reduction of both the signal and the sampling noise contributions to the empirical occurrences by the same factor $\sqrt{s^{L-1}}$. Therefore, weight sharing does not affect the sample size required for synonymic invariance in the one-step setting.
```

## Derivation

Section III.3 of [[cagnetta2023how]], in the subsection "Including all patches via weight sharing", extends the single-patch calculation of Section III.3 to all $s^{D-1}$ nonoverlapping patches of an input by averaging the empirical occurrences in the class-conditional frequencies. The source argues that the average lowers the signal and the sampling noise by the same factor $\sqrt{s^{D-1}}=s^{(D-1)/2}$, so the balance point of the two, $P_{\star} \simeq C q^D$ from Section III.2, is unchanged. The argument is a scaling argument within the signal-versus-noise analysis of Section III.2 and the one-step gradient-descent computation of Section III.3, not a theorem about end-to-end training of deep convolutional networks.

## Remarks

- The source's symbol for the characteristic sample size is `P_c`, for the number of synonyms `m`, for the number of classes `n_c` and for the depth `L`; this note writes $P_{\star}$, $q$, $C$ and $D$. The value $P_{\star} \simeq C q^D$ is the same as the [[Signal against sampling noise sets the sample complexity of the random hierarchy model|characteristic sample size]] derived in Section III.2.
- Weight sharing enters here only through the replacement of the one-patch network by a one-hidden-layer convolutional network with filter size $s$ and nonoverlapping patches, holding fixed the local patch, the one-step gradient-descent rule and the Gaussian readout. The result therefore does not say that weight sharing is irrelevant for deeper networks, for multi-level composition, or for end-to-end gradient descent; the paper's end-to-end measurements instead compare [[Deep networks learn the random hierarchy model from polynomially many samples|deep convolutional networks]] with [[Fully connected networks need a larger sample complexity than tailored convolutional ones|deep fully connected networks]], which differ in both local connectivity and weight sharing.
- The source also notes that a distance-based clustering method acting on these representations can identify synonyms at $n \simeq \sqrt{C} q^D = P_{\star}/\sqrt{C}$, much smaller than $P_{\star}$ when $C$ is large, and says that whether standard end-to-end training can attain that sample complexity is open (Section III.3, "Improved sample complexity via clustering").
- The two-layer fully connected network reading the whole input rather than one patch is cursed in the random hierarchy model ([[Two-layer networks are cursed on the random hierarchy model]]).
