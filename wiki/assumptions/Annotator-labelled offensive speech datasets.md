---
type: assumption
summary: Two offensive-speech datasets are labelled by pools of human annotators, each comment by several annotators, with binary offensive and non-offensive labels.
axis: [data, target]
source: "[[dutta2024annotator]]"
locator: "Section 4.1"
review: draft
---

The data are two English offensive-speech datasets, Toxicity Ratings and VOICED. A sample of 20,000 Toxicity Ratings comments has each set of 20 comments labelled by the same five annotators, and VOICED has 2,338 YouTube comments annotated by 726 annotators. Five-point toxicity ratings are collapsed to binary offensive and non-offensive labels, and annotators include Democrats, Republicans and Independents.

```quote
We consider two datasets on web toxicity: $\mathcal{D}_{\texttt{TR}}$ and $\mathcal{D}_{\texttt{VOICED}}$. $\mathcal{D}_{\texttt{TR}}$ contains 107,620 comments from multiple social web platforms (Twitter, Reddit, and 4chan) collectively annotated by 17,280 annotators. We sample 20,000 comments from $\mathcal{D}_{\texttt{TR}}$ for our experiments ensuring that each set of 20 comments is annotated by the same five annotators, thereby retaining the structure of the original dataset. $\mathcal{D}_{\texttt{VOICED}}$ includes 2,338 YouTube comments annotated by 726 annotators. Both datasets include annotators from diverse political backgrounds with at least 28% (Table 1) representation from each major political affiliation – Democrats, Republicans, and Independents. In both datasets, comments are rated on a five-point scale of toxicity. To avoid rare classes, we convert these categories into binary labels. The lowest two toxic categories are mapped to non-offensive class, and the rest are mapped to offensive class.
```

## Remarks

- The labels are subjective human judgments, not a trusted ground-truth label: the source notes that disagreement can arise from justified differences of opinion as well as from poor work (Section 7.2).
- The source says that the sampled Toxicity Ratings data keep each set of 20 comments annotated by the same five annotators, so annotators overlap on items inside such a set.
