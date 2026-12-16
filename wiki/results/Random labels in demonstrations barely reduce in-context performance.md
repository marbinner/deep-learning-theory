---
type: result
summary: Replacing gold labels with random labels costs 0 to 5 percentage points of in-context performance for nearly all of the 12 model settings of 6 decoder-only language models, though a few dataset-model pairs fall by much more.
rigor: empirical
provenance: published
source: "[[min2022rethinking]]"
locator: "Sections 4.1, 4.2 and 5; Figures 1, 3, 4, 5 and 6"
models: []
architectures: ["[[Transformers]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Natural-text classification benchmarks with in-context demonstrations]]"]
uses: ["[[GPT-3 performs tasks from demonstrations without gradient updates]]"]
unreported: [target]
review: draft
---

Across 6 decoder-only dense language models from 774 million to 175 billion parameters, each read with a direct and a channel inference method — 12 models in all — and 26 classification and multiple-choice datasets, replacing the gold labels in the demonstrations with labels drawn uniformly at random lowers performance by 0 to 5 percentage points for nearly all models: 2.6 points on average for classification and 1.7 points for multiple-choice tasks. A few dataset-model pairs fall by much more, by nearly 14 points in the most extreme case. Performance with random labels is close to performance with gold labels; the paper compares demonstrations with always incorrect labels, a different variant, with no demonstrations, and finds them better there on the model-task pairs it reports.

The paper measures what each part of the demonstrations contributes on its own, one aspect removed at a time; these variants are measured on five classification and four multi-choice datasets of Section 4.2, not on the 26 of the first paragraph. Replacing the inputs with text from an external corpus, which keeps the label space and the format, costs 3 to 16 percentage points in Channel MetaICL, Direct GPT-J and Channel GPT-J, with Direct MetaICL the exception the paper puts down to meta-training; replacing the labels with random English words, which keeps the distribution of the input text and the format, costs 5 to 16 percentage points in the direct models and 0 to 2, or sometimes an increase, in the channel models. Keeping the format retains most of the gain when only the inputs or only the label set are used: 95% and 82% of the improvement with Direct MetaICL, and 82%, 87%, 86% and 75% with the channel models.

```quote
Demonstrations w/ random labels are formed with random labels, instead of gold labels from the labeled data. Each $x_{i}$ ($1\leq i\leq k$) is paired with $\tilde{y}_{i}$ that is randomly sampled at uniform from $\mathcal{C}$. [...] We then find that replacing gold labels with random labels only marginally hurts performance. The trend is consistent over nearly all models: models see performance drop in the range of 0–5% absolute. There is less impact in replacing labels in multi-choice tasks (1.7% on average) than in classification tasks (2.6% absolute). [...] In Appendix C.2, we provide additional results showing that (1) selecting random labels from a true distribution of labels (instead of a uniform distribution) reduces the gap even further, and (2) the trends may depend on the dataset, although the overall trend is consistent over most datasets. [...] In contrast, GPT-J in classification sees relatively significant performance drop with more incorrect labels, e.g., nearly 10% drop in performance when always using incorrect labels. Still, always using incorrect labels is significantly better than no demonstrations.
```

## Method

Empirical. [[min2022rethinking]] use 16 demonstrations, 5 random seeds and 26 datasets, and evaluate both a direct and a channel inference method; the larger models are evaluated on 6 datasets with 3 seeds. The setup is Section 3, the comparison of gold and random labels is Section 4.1, the three ablations of Section 4.2 run on five classification and four multi-choice datasets (MRPC, RTE, Tweet_eval-hate, SICK and poem-sentiment; OpenbookQA, CommonsenseQA, COPA and ARC), and the analysis of the other aspects of demonstrations in Section 5 uses those same nine datasets.

## Remarks

- The result concerns classification and multiple-choice tasks in language models. The paper says that synthetic tasks with limited inputs may rely on the gold labels more, and that some dataset-model pairs differ substantially from the average.
- The paper's own reading is that, under a strict definition of learning as capturing the input-label correspondence given in the training data, the models do not learn new tasks at test time and may instead use the prior from pretraining; under a broader definition, which includes adapting to the input and label distributions and the format the demonstrations suggest, they do learn the task.
- The paper also reports that the drop is small when the number of demonstrations varies (0.8 to 1.6 percentage points, with an exception of 4.4 in classification at $k=4$), measured on Channel MetaICL and Direct GPT-J, which the paper names as the best models under 13B in each task category, and that the trend also holds with hand-written templates, for which it names no models. Sampling the random labels from the true distribution of labels narrows the gap further.
- This is not a statement about the small models trained on function classes in the other results on this page.
