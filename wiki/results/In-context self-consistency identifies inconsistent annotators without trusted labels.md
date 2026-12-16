---
type: result
summary: Scoring each human annotator by how well in-context Mistral-7B predicts their held-out labels identifies inconsistent annotators and improves group-level offense modeling without trusted ground-truth labels.
rigor: empirical
provenance: published
source: "[[dutta2024annotator]]"
locator: "Sections 3.1, 6.1, 6.3 and 6.4, Tables 2, 3, 4 and 5"
assumes: ["[[Annotator-labelled offensive speech datasets]]", "[[In-context modeling of one annotator]]", "[[In-context prediction scored by F1 against held-out annotator labels]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization]
review: draft
---

On Toxicity Ratings and VOICED, [[In-context modeling of one annotator|in-context modeling of an annotator's own labels]] with ten demonstrations gives an F1 score used as a consistency proxy. Removing annotators whose score is below $\kappa=0.45$ raises the F1 score of group-level offense modeling above keeping every annotator for nearly all political groups, and also beats filtering by CrowdTruth (at comparable annotator retention on Toxicity Ratings). Across Mistral-7B-instruct, Llama3-8B-instruct and GPT-3.5-turbo, the sets of inconsistent annotators overlap with Jaccard similarity at least 0.60, while their overlap with CrowdTruth is at most 0.40.

```quote
We evaluate the proposed framework on $\mathcal{D}_{\texttt{TR}}$ and $\mathcal{D}_{\texttt{VOICED}}$. In each dataset, we model the perception of offense for each political group: Democrat, Republican, and Independent. As mentioned earlier, our framework requires setting a value for the hyperparameter $k$. To study the impact of $k$, we run experiments for the following values of $k:\{0,0.35,0.45,0.5,0.6\}$. The case $k=0$ serves as the baseline where we do not remove any annotators from the dataset. Figures 2 and 3 illustrate the performance (F1-score on the test set) at various values of $k$ for $\mathcal{D}_{\texttt{TR}}$and $\mathcal{D}_{\texttt{VOICED}}$, respectively. In general, in both the datasets, across all political groups, we observe an upward trend in the F1-score as the value of $k$ increases with noticeable fluctuations for Independents. In almost all instances, the F1-score achieved with $k=0.45$ surpassed the baseline performance, suggesting the effectiveness of the proposed method. We also note
for most cases with $k>0.5$, the performance either plateaus or declines slightly. It suggests that while increasing $k$ generally improves model performance up to a point, there may be a threshold beyond which further increase in $k$ does not yield additional benefits and might even be detrimental.
```

## Method

Empirical. [[dutta2024annotator]] split each annotator's labels into 10 random training annotations and the remaining test annotations, prompt Mistral-7B-instruct with the training annotations as demonstrations, and compute the F1 score on the test annotations (Section 3.1). They sweep the threshold $\kappa$ over $\{0,0.35,0.45,0.5,0.6\}$ and measure group-level offense-modeling F1 after removal, using 15 demonstrations sampled from each group's training set (Sections 3.2 and 6.1). They compare to CrowdTruth and test Llama3-8B-instruct and GPT-3.5-turbo (Sections 6.3 and 6.4). They report five random seeds for their method and do not report how the language models were initialized, since they use released weights.

## Remarks

- This is the closest result in the sources read to estimating annotator reliability without trusted labels, but it measures each annotator's internal consistency separately. It does not compare several annotators on shared items, estimate their relative error rates, or recover reliability from overlap.
- The source itself notes that it cannot separate justified disagreement from inconsistency, that LLM bias may affect the score, and that the score is less reliable for annotators with few annotations (Section 7).
