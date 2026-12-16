---
type: result
summary: Ablating top task-recognition heads collapses label-set recognition and accuracy, ablating top task-learning heads lowers accuracy with little change to label-set recognition, and shuffled demonstration text removes its effect.
rigor: empirical
provenance: published
source: "[[yang2025localizing]]"
locator: "Section 4.2, Figures 7 and 8"
about: ["[[Learning a task or recognizing one]]", "[[In-context learning]]"]
shows: ["[[Task recognition]]", "[[Task learning]]"]
assumes: ["[[Seven classification datasets with eight-shot demonstrations]]", "[[Causal language modeling on natural text]]"]
unreported: [target, initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

On seven classification datasets with eight-shot demonstrations and six open-weight language models, [[yang2025localizing]] score attention heads with Task Subspace Logit Attribution and ablate the top 3% of task-recognition heads or task-learning heads. Removing top task-recognition heads collapses the Task Recognition Ratio — the proportion of predictions within the in-context label set — from nearly 100% to about 20%, with a drastic drop in accuracy. Removing top task-learning heads lowers accuracy by about 30% but reduces the Task Recognition Ratio by only about 10%. In a complementary perturbation test, shuffling the character order of demonstration texts destroys the text-label mapping: under shuffled text, ablating task-learning heads barely matters while ablating task-recognition heads remains devastating. Replacing demonstration labels with arbitrary tokens instead alters the label space: ablating task-recognition heads then has little effect while ablating task-learning heads behaves as in the standard setting. The paper reads this as evidence that the two components can be independently controlled.

```quote
Figure 7 confirms our conjecture. Removing top TR heads collapses the TR ratio from nearly 100% to $\sim$20%, leading to a drastic accuracy drop. In contrast, removing top TL heads lowers accuracy by $\sim$30% but only slightly reduces the TR ratio (by $\sim$10%). This highlights a key property: separability, i.e., TR and TL can be independently controlled and intervened upon, consistent with the conclusions in Pan et al. (2023) achieved through input perturbations. (see Subsection H.1 for other models).
[...]
As shown in 8(a), when texts are shuffled, TL ablation barely matters while TR ablation remains devastating. Conversely, in 8(b), TR ablation has little effect, compared to the significant impact shown in Figure 7, since the recognized label space has shifted, while TL ablation behaves as in the standard case. These results confirm the robustness of TR/TL independence across diverse ICL settings (see Subsection H.2 for other models).
```

## Method

Empirical. [[yang2025localizing]] compute head scores from the first 50 queries of each dataset and sum them over prompts; the TR score is the norm of the head output projected onto the subspace of label unembeddings and the TL score is its alignment with the average correct-minus-incorrect label direction inside that subspace (Section 3.2, Eqs. (2) and (3)). They ablate the top 3% of heads identified by each score, averaged over the seven datasets; the seven datasets have four with two labels, two with three and one with six, with random-guessing accuracy 40.48% (Section 4.2). Perturbations shuffle the characters of demonstration texts or replace demonstration labels with arbitrary tokens such as numbers (Section 4.2, Figure 8). Results are reported on Llama3-8B unless stated otherwise, with replications in appendices.

## Remarks

- The Task Recognition Ratio measures whether the prediction lies in the in-context label set; accuracy is bounded above by it. Ablating task-recognition heads disrupts both, while ablating task-learning heads mainly disrupts accuracy.
- The result is about attention heads in classification tasks with eight-shot prompts; the paper notes that in generation tasks the label space is not a fixed finite set, and studies an LLM-generated review-generation task with steering (Section 4.3).
- The task-learning head score is a heuristic built on the task subspace; the paper's Theorem 1 concerns the task-recognition score only (Section 3.2).
