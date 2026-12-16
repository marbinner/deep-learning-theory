---
type: assumption
summary: "The FMoW-CS training set: satellite images paired with labels so that 90% follow a fixed region–label pairing and 10% do not, five of the thirty labels kept, and half of the training labels flipped."
axis: data
source: "[[sanyal2024accuracy]]"
locator: "Section 2.2 and Appendix B.4"
review: draft
---

The training data is the FMoW-CS dataset: satellite images of five classes, one for each of five geographic regions, drawn from the Functional Map of the World benchmark, with the out-of-distribution test set the original WILDS test set for FMoW, split by a timestamp — images before it in distribution, images after it out. Labels are drawn according to a fixed region–label pairing with spurious correlation level $0.9$: $90\%$ of the training set follows the pairing and $10\%$ matches no region–label pair; then a fraction $0.5$ of the training labels is replaced by another label.

```quote
We use the domain-label pairing originally used by Shi et al. [35], which ensures that if the dataset is sampled according to this pairing, the population of each class relative to the total number of examples remains stable. In this work, we use a spurious correlation level of 0.9, meaning 90% of the training dataset follows the domain-label pairing, while the remaining 10% does not match any domain-label pairs. [...] To simplify the problem further, we only select five labels instead of all thirty, which is the first in each of the rows. [...] Similar to our previous experiments, we also introduce label noise with a probability of 0.5. For the OOD test data, we use the original WILDS [17, 30] test set for FMoW, which essentially creates a distribution shift by thresholding based on a timestamp; images before that timestamp are ID and images after are OOD.
```

## Remarks

- The spurious correlation level and the label noise of $0.5$ are the values the source uses in its FMoW experiments; the note keeps them as the source states them, since the result that uses this condition measured them.
- The label noise here replaces labels by another label without saying how the replacement is drawn; [[Randomized label flipping]] is the related condition on the target, which this note's dataset does not by itself fix.
- The source reports the two ingredients separately: spurious correlations without label noise are insufficient to enforce Accuracy-on-the-wrong-line (its Section 2.2), and the same images without the spurious region–label pairing show almost zero correlation between the in- and out-of-distribution accuracies (its Figure 10).