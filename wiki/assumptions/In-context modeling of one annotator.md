---
type: assumption
summary: Ten annotations of one annotator are used as in-context demonstrations to predict that annotator's labels on their remaining comments.
axis: algorithm
source: "[[dutta2024annotator]]"
locator: "Section 3.1"
review: draft
---

For each annotator separately, 10 of their labelled comments are randomly chosen as in-context demonstrations for a pretrained language model, and the model predicts the annotator's labels on the remaining comments. The annotator's labels are used as the target of the prediction; the prompt mixes no comments from other annotators.

```quote
We hypothesize that annotators who show inconsistent annotation patterns are difficult to model. We individually model each annotator using a state-of-the-art LLM, Mistral-7B-instruct [19], and utilize the model’s performance (ease of modeling) as a proxy for the annotator’s consistency. For each annotator, we randomly split their annotations into two sets – the first set (training set) contains 10 data points, and the second (test set) contains the rest. Using the training set as in-context learning (ICL) [10, 25] examples, we prompt Mistral-7B-instruct to predict the labels for the test set. The detailed prompt can be found in Figure 4. Then, we compute the F1-score to evaluate the model’s performance. A high F1 score indicates the annotator is easy to model and, hence, consistent, and a low score indicates the opposite. We define a hyperparameter ($k$) that acts as a threshold. If, for a given annotator, the F1-score is less than $k$, we mark them as inconsistent and remove them from the dataset.
```
