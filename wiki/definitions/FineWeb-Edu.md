---
type: definition
kind: object
family: dataset
summary: "FineWeb-Edu: the 1.3 trillion tokens of English web text that an educational classifier, trained on Llama 3's scores of FineWeb pages, keeps out of FineWeb."
axis: data
source: "[[penedo2024fineweb]]"
locator: "Section 4"
modality: text
task: "Predicting the next token of the text of the page, for [[autoregressive next-token objective|next-token prediction]] in pretraining; the page itself carries no label"
examples: 1.3e12
classes:
input-size:
synthetic: no
built-from: "[[FineWeb]]"
review: draft
---

**FineWeb-Edu** is the part of the [[FineWeb]] corpus of English web text that an educational quality classifier keeps: 1.3 trillion tokens, counted with the GPT-2 tokenizer, of the documents whose educational score is at least 3 on the 0-to-5 scale that the classifier of [[penedo2024fineweb]] gives a page. The classifier is a linear regression on top of the frozen Snowflake-arctic-embed-m encoder, fine-tuned on 410,000 scores that Llama-3-70B-Instruct wrote for 460,000 randomly sampled pages of FineWeb with an additive prompt, and it was run over the 15 trillion tokens of FineWeb, which took 6,000 H100 GPU hours. The dataset card of the released corpus says the scores removed 92% of FineWeb, and a 1.71B-parameter model trained on 350 billion tokens of what remains scores higher on knowledge and reasoning benchmarks than one trained on FineWeb, with MMLU going from 33% to 37% and [[AI2 Reasoning Challenge|ARC]] from 46% to 57% (Section 4).

```quote
An interesting approach has recently emerged for filtering LLM training datasets: using synthetic data to develop classifiers for identifying educational content. [...] The resulting dataset, FineWeb-Edu, contains 1.3 trillion tokens. [...] To build the synthetic annotations, we use Llama-3-70B-Instruct to score 460,000 randomly sampled webpages from the FineWeb CC-MAIN-2024-10 snapshot for their educational quality on a scale from 0 to 5. [...] To scale our filtering to the entirety of FineWeb, we trained a linear regression model [...] We fine-tuned this linear regressor on 410,000 of our Llama 3 synthetic annotations for 20 epochs with a learning rate of 3e-4 [...] After training, we rounded the model’s output scores to integers from 0 to 5. [...] With a threshold of 3, the model achieved an F1 score of 82% on the validation set [...] Applying the classifier to the 15 trillion tokens of FineWeb required 6,000 H100 GPU hours.
```

## Remarks

- The paper gives the size of the corpus in tokens and no number of documents, so `examples` holds the 1.3 trillion tokens of the paper, counted with the GPT-2 tokenizer, which is the tokenizer that counts the tokens of the corpus.
- What the classifier was trained to see is a level of text and not a subject: the prompt asks for pages useful "for teaching from primary school to grade school levels", and the paper prompted the annotator away from highly technical pages such as arXiv abstracts and submissions. Measured by a projection of sentence embeddings and DBSCAN clustering, the surviving pages are more often on "Education, Learning, Teaching" and "History, Culture, Politics" and less often on "Business, Finance, Law", "Entertainment, Film, Theater" and "Places, Travel, Real Estate" than those of FineWeb (Section 4.1).
- The corpus is a subset of [[FineWeb]] and adds no text of its own: every document of FineWeb-Edu is a document of FineWeb, kept or dropped by its educational score, and it carries the filtering of FineWeb with it, the educational classifier being one more step of that pipeline (Appendix A). The paper says nothing of a deduplication of the subset beyond the deduplication of FineWeb itself; the dataset card of the released corpus points to a deduplicated version of FineWeb-Edu in the SmolLM-Corpus dataset and reports that its deduplication had no impact on model performance in their ablation setup, a 1.8B model trained on 350B tokens.
- The paper releases both datasets under ODC-By v1.0, subject to Common Crawl's terms of use (Section 1; Appendix A), and the dataset card of the released repository gives the same licence. The family of entries has no property for a licence or for an address, so those of the corpus and of the classifier that made it are left to this note: `https://huggingface.co/datasets/HuggingFaceFW/fineweb-edu` and `https://huggingface.co/HuggingFaceFW/fineweb-edu-classifier`. The entry is `review: draft`: it is written from the paper and the dataset card of the released corpus and has not been checked against them.
- A looser threshold of 2 keeps 5.4 trillion tokens and is released as a separate corpus, `FineWeb-Edu-score-2`; the dataset card reports that it is worse than the threshold of 3 on the aggregate score but still better than FineWeb.