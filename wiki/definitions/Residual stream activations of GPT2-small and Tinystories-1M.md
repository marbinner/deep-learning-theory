---
type: definition
kind: object
axis: data
summary: The residual stream activations of GPT2-small before attention layer 6, with runs at layers 2, 6 and 10, and of Tinystories-1M before the 5th of 8 layers, on which braun2024identifying trains its sparse autoencoders.
source: "[[braun2024identifying]]"
locator: "Section 3 and Appendix A"
review: draft
---

The **residual stream activations of GPT2-small and of Tinystories-1M** are the vectors read from the residual stream at the layers braun2024identifying studies: before attention layer 6 of GPT2-small, with the main comparisons at that layer and further runs at layers 2, 6 and 10 in Appendix A.1, and before the 5th of 8 layers of Tinystories-1M in Appendix A.2. The autoencoders replace the original activations at these layers with their reconstruction, and the end-to-end training optimizes the Kullback-Leibler divergence between the output distribution of the original model and that of the model with the reconstruction passed through the remaining layers.

```quote
We show results for experiments performed on GPT2-small’s residual stream before attention layer $6$. [...] We also tested our methods on Tinystories-1M, a $1M$ parameter model trained on short, simple stories [Eldan and Li, 2023]. Figure 5 shows our key results generalising to the residual stream halfway through the model (before the $5^{\text{th}}$ of $8$ layers).
```

## Remarks

The paper reports that the results at layers 2, 6 and 10 of GPT2-small and on Tinystories-1M are qualitatively similar to the main results at layer 6; the main comparison of the three autoencoder types is at layer 6 of GPT2-small.