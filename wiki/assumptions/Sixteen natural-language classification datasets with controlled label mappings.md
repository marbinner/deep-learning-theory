---
type: assumption
summary: Prompts on 16 natural-language classification datasets across four task types, with demonstration labels correct, random from the label space, or mapped to abstract characters under minimal prompts.
axis: [data, target]
source: "[[pan2023what]]"
locator: "Sections 2, 3.1 and 3.3"
review: draft
---

The tasks are $16$ classification datasets across four task types: sentiment analysis, toxicity detection, natural language inference or paraphrase detection, and topic or stance classification. A prompt consists of $K$ input-label demonstrations sampled from the training set of one dataset for each test input, followed by the test input. The label treatment varies in three ways:

- **Gold:** natural-language prompts with correct input-label pairs, reflecting both [[Task recognition]] and [[Task learning|task learning]].
- **Random:** the same natural-language prompts with demonstration labels sampled uniformly at random from the label space, reflecting task recognition only.
- **Abstract:** minimal prompts with no task instructions, and labels replaced by a random bijection from the label space to abstract characters such as numbers, letters or symbols, so that the displayed input-label mappings are new.

```quote
- •
Gold: the standard ICL setting where we use natural prompts and gold input-label pairs. This setup reflects both TR and TL abilities.

- •
Random: similar to Min et al. (2022), we use the same natural prompts as Gold and sample demonstration labels uniformly at random from the label space. This setup reflects TR only.

- •
Abstract: we use minimal prompts (which provide no task information) and characters with no clear semantic meanings (e.g. numbers, letters, and random symbols)
as the label for each class.
We found that even abstract labels may have biases in pre-training, e.g., “0” is biased towards negative.
Hence, for each prompt $x_{1},y_{1},\ldots,x_{K},y_{K}$, we randomly sample a 1-1 mapping $\phi:\mathcal{Y}\rightarrow\mathcal{Y}^{*}$ to avoid any bias, and no task-specific information is leaked in either the prompt template or the label space. To evaluate the model’s Abstract performance, we measure its accuracy using $\phi(y_{\text{test}})$ as target labels.
Since these input-label mappings are never seen in pre-training, it reflects the TL ability.
```

## Remarks

- The condition fixes the datasets and the three label treatments; a statement that assumes it names the models, the number of demonstrations and what it measures in its own text.
- The datasets are drawn from those of [[min2022rethinking]], excluding multi-choice datasets so that the abstract-label treatment can be applied (Section 3.1).
