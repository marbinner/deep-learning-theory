---
type: result
summary: Replacing gold labels with random labels costs 0 to 5 percentage points of in-context performance for nearly all of 12 language models, though a few dataset-model pairs fall by much more.
rigor: empirical
provenance: published
source: "[[min2022rethinking]]"
locator: "Section 4.1 and Figures 1 and 3"
uses: ["[[GPT-3 performs tasks from demonstrations without gradient updates]]"]
review: draft
---

Across 12 decoder-only language models from 774 million to 175 billion parameters and 26 classification and multiple-choice datasets, replacing the gold labels in the demonstrations with labels drawn uniformly at random lowers performance by 0 to 5 percentage points for nearly all models: 2.6 points on average for classification and 1.7 points for multiple-choice tasks. A few dataset-model pairs fall by much more, by nearly 14 points in the most extreme case. Performance with random labels stays well above performance with no demonstrations.

The model still gains from the other parts of the demonstrations. Removing the input-label mapping while keeping the label space, the distribution of the input text and the format of the input-label pairs retains much of the improvement, and always using incorrect labels still beats no demonstrations on most of the models.

## Method

Empirical. [[min2022rethinking]] use 16 demonstrations, 5 random seeds and 26 datasets, and evaluate both a direct and a channel inference method; the larger models are evaluated on 6 datasets with 3 seeds. The setup is Section 3, the comparison of gold and random labels is Section 4.1, and the analysis of the other aspects of demonstrations is Section 5.

## Remarks

- The result concerns classification and multiple-choice tasks in language models. The paper says that synthetic tasks with limited inputs may rely on the gold labels more, and that some dataset-model pairs differ substantially from the average.
- The paper's own reading is that, under a strict definition of learning as capturing the input-label correspondence, the models do not learn a new task at test time, while they do adapt to the input distribution, the label space and the format.
- This is not a statement about the small models trained on function classes in the other results on this page.
