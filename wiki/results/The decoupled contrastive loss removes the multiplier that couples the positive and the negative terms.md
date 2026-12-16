---
type: result
kind: proposition
summary: The InfoNCE loss of SimCLR multiplies every partial gradient of one anchor by one number, the probability that the anchor's own view is not selected, and removing the positive term from the denominator removes it.
rigor: proved
provenance: published
source: "[[yeh2022decoupled]]"
locator: "Propositions 1 and 2, Equations 7-9"
independent-of: [initialization, regime]
about: ["[[False negatives in contrastive learning]]"]
uses: ["[[Contrastive loss]]", "[[InfoNCE loss]]"]
review: draft
---

Let the batch hold $B$ examples, each seen through two augmented views mapped by the encoder and the projector to unit vectors, and let the negative sum of one view be `U_{i,k}`, the sum of the exponentials of its inner products with every other view of the batch divided by the temperature. Then every partial gradient of the InfoNCE loss of that view carries one multiplier,

$$q_{B,i}^{(1)} = 1 - \frac{\exp(\langle \mathbf{z}_i^{(1)}, \mathbf{z}_i^{(2)}\rangle/\tau)}{\exp(\langle \mathbf{z}_i^{(1)}, \mathbf{z}_i^{(2)}\rangle/\tau) + U_{i,1}} ,$$

which is the probability that the anchor's own view is not the selected negative, and dropping the positive term from the denominator leaves the loss

$$L_{\mathrm{DC},i}^{(k)} = -\langle \mathbf{z}_i^{(1)}, \mathbf{z}_i^{(2)}\rangle/\tau + \log U_{i,k} ,$$

whose partial gradients carry no such multiplier: the positive pair and the negatives then enter the gradient separately.

> [!notation]
> - $\mathbf{z}_i^{(k)}$ — the output of the encoder and the projector on view $k$ of example $i$, a unit vector: the source's `\mathbf{z}_{i}^{(k)}`. The wiki has no symbol for the projection of an embedding.
> - $U_{i,k}$ — the sum of the negative exponentials of view $k$ of example $i$, the sum of $\exp$ of the inner products of that view with every other view of the batch over the temperature: the source's `U_{i,k}`.
> - $q_{B,i}^{(1)}$ — the multiplier of the partial gradients of the InfoNCE loss of view $1$ of example $i$ of a batch of size $B$: the source's `q_{B,i}^{(1)}`, written as a symbol here so that the statement can say what it is.
> - $L_{\mathrm{DC}}$ — the decoupled contrastive loss: the sum over views and examples of the loss above, with the positive term of the denominator of [[InfoNCE loss]] removed.
> - $\tau$ — the temperature of [[InfoNCE loss]]; the source's own symbol, quoted as code here.

```quote
As we can see, all of the partial gradients in Equation 1 are modified by the common NPC multiplier $q_{B,i}^{(k)}$ in Equation 7. [...] Removing the positive pair from the denominator of Equation 1 leads to a decoupled contrastive learning loss. If we remove the NPC multiplier $q_{B,i}^{(k)}$ from Equation 1, we reach a decoupled contrastive learning loss [...] .
```

## Proof

The source states Proposition 1 for the gradient of one term of the SimCLR loss and proves it, and Proposition 2 with it, in the Appendix: the gradient of the cross-entropy over the negative sum is the difference of the gradient of the numerator and the average of the gradients of the denominator, and the two share the factor $1 - \exp(\langle \mathbf{z}_i^{(1)}, \mathbf{z}_i^{(2)}\rangle/\tau) / (\exp(\langle \mathbf{z}_i^{(1)}, \mathbf{z}_i^{(2)}\rangle/\tau) + \texttt{U}_{i,1})$; the numerator's gradient cancels it exactly when the positive term is not in the denominator.

## Remarks

- What the source says of the multiplier and of false negatives are two separate things. The source says the multiplier is small when the SSL classification task is easy, and gives the two cases it names: easy negatives far from the anchor, and a positive sample close to the anchor; and it says a small batch makes the task simpler, so the learning efficiency is reduced with a small batch size (Section 2, under Equation 7). It never connects the multiplier to same-class negatives, and "what it means for false negatives" is the wiki's extension: under the wiki's reading the multiplier is a weight on the whole gradient of an anchor, so an anchor whose task is made easy by false negatives is trained under the same reduction. The source does not say which negatives are false, and its negatives are every other view of the batch whether or not it shares the anchor's class; this statement is about the coupling of the positive and the negative terms, not about their class. It is therefore the one place of the four papers where the batch size enters through the objective rather than through the fraction of same-class negatives, which is what [[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]] describes.
- Both propositions are about the gradient of one term of the loss and hold for any encoder, any projector and any batch; nothing here says what representation the decoupled loss learns, and the source supports that by measurement (Section 4).
- The source's own account of the batch-size limits, in the subsection "DCL Convergence for Large Batch Sizes" of Section 5: the gain of DCL over the InfoNCE baseline is smaller at large batch size, and the source gives its reason there as the InfoNCE multiplier $q_B$ approaching $0$ as the batch grows (e.g., to $1024$), with the InfoNCE loss converging to the decoupled one as the batch size approaches infinity (Table 9). Elsewhere the source says the opposite: Figure 1 reports that $q_B$ approaches $1$ as the batch size grows and clusters towards $0$ at small batch size (Figure 1, Section 1). The note quotes both and takes no position on which way $q_B$ moves. An alignment-and-uniformity loss without the multiplier has, the source adds, a negative-negative coupling of its own (Appendix 5).
- [[chuang2020debiased]] and [[saunshi2019theoretical]] bound what the loss says about the supervised loss; this statement is about what the loss says to the gradient, and the two are not comparable: one changes the objective, the other the weight of one term of it.
