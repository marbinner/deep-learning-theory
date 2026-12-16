---
type: result
summary: "On Llama2-7B on an entity tracking task, adding a step along the ordering subspace's principal direction shifts an entity's predicted attribute to the next ordering index."
rigor: empirical
provenance: published
source: "[[dai2024representational]]"
locator: "Section 4.3, Direct Editing OI Subspace, Figures 3 and 4"
shows: ["[[Ordering ID subspace]]"]
about: ["[[Entity binding]]"]
assumes: ["[[Entity tracking task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On an [[Entity tracking task]] with seven entity-attribute pairs, [[dai2024representational]] find the first principal component of a low-rank [[Ordering ID subspace]] of Llama2-7B's entity activations and edit an entity's activation along that direction. Adding one step to the leftmost entity makes the model predict the attribute at the next ordering index — for example, it answers "stone" instead of "coffee" for "Box Z" — and adding two steps makes it predict the attribute two indices later, such as "map". Across six relation datasets, the logit difference of the original attribute falls as the step grows while the logit difference of another attribute peaks at the step equal to its ordering index, and the proportion of each attribute predicted rises at the matching step. The paper reports the same pattern on Llama3-8B, Qwen1.5-7B, Pythia-6.9B and Float-7B in its appendices.

```quote
Table 1 lists several examples under the OI subspace intervention on the entity tracking dataset Kim and Schuster (2023); Prakash et al. (2024). We also list the examples from other datasets in Appendix (§A.7). We can see that when adding $1$ step along OI-PC, the model selects “stone” for entity “Z” instead of its original attribute “coffee”. Similarly, when the step is doubled, the model will select attribute “map” for the entity, and so on. This indicates that changing the value along OI-PC can induce the swap of attribute. [...] Given a candidate attribute, its LD peak roughly corresponds to the number of steps that is equal to its BI. For instance, when adding $3$ steps, the points of BI_3 (i.e., attributes of BI$=3$) achieve the highest LD score. This indicates that by adjusting the value along the OI-PC, we can adjust BI information and thus increase the logit score of the corresponding attribute.
```

## Method

The source projects the entity activation at layer 8 into the OI subspace found by PCA of 1000 contexts, edits it by adding a scaled step along the first principal component with the second component fixed, and measures the logit difference of each candidate attribute and the fraction of predictions that flip to it, over six relation datasets on Llama2-7B. It also applies activation steering along the same subspace and reports the same trend (Section 4.4). The paper's notation writes the ordering index as OI and the first principal component as OI-PC; this note uses ordering index.

## Remarks

The result is empirical and on synthetic entity tracking data. The paper notes that attributes are sometimes repeated or skipped after an edit because each ordering index is represented as a continuous range on the principal component, so after the step a sample can remain in the same range or skip a neighbouring range (Section 4.3), and its limitations say it has not identified the circuit that produces or uses the subspace.
