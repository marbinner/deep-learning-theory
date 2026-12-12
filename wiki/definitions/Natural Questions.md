---
type: definition
kind: object
family: benchmark
summary: "An open-domain question answering benchmark of real Google search queries paired with Wikipedia pages and annotated with long and short answers."
source: "[[kwiatkowskinatural]]"
locator: "Abstract; Sections 1, 3, 3.1 and 5"
measures: "Whether a system can answer a real information-seeking question from an entire Wikipedia page, by selecting a long answer (a paragraph, table or list that contains all the information needed to infer the answer) and, where applicable, a short answer (one or more entities, or yes or no), and by deciding when the page has no answer."
domain: [knowledge, language, reasoning]
metric: "Accuracy against five-way annotations with the paper's threshold of two: a non-null answer is correct when at least two of the five annotators gave a non-null answer and the model's answer is one of the five annotations, and a NULL answer is correct when fewer than two gave a non-null answer. The paper reports precision and recall separately for long and short answers."
items: 323045
review: draft
---

**Natural Questions** (NQ) is an open-domain question answering benchmark built from real queries: each item is a question that multiple users issued to the Google search engine, of 8 words or more, paired with the Wikipedia page that the search engine ranked highest among its top 5 results ([[kwiatkowskinatural|Kwiatkowski et al. 2019]], Sections 1 and 3.1). A model receives the question and the whole Wikipedia page and must return a long answer, an HTML bounding box such as a paragraph or table that contains all the information needed to infer the answer, and, where applicable, a short answer, one or more entities within the long answer or a yes or no, or NULL when no single bounding box contains the answer or no short answer is possible ([[kwiatkowskinatural|Kwiatkowski et al. 2019]], Sections 1 and 3). The public release holds 323,045 items: 307,373 training examples with single annotations, 7,830 development examples and 7,842 test examples, the latter two with five annotations each ([[kwiatkowskinatural|Kwiatkowski et al. 2019]], Abstract). A system is scored against the five annotations with the paper's measure: a non-null answer is correct when at least two of the five annotators gave a non-null answer and the system's answer is one of the five annotations, and a NULL answer is correct when fewer than two did ([[kwiatkowskinatural|Kwiatkowski et al. 2019]], Section 5.1). The paper reports precision and recall separately for long and short answers, and on the development set its super-annotator reaches 90.0% precision and 84.6% recall on long answers and 79.1% and 72.6% on short answers ([[kwiatkowskinatural|Kwiatkowski et al. 2019]], Section 5.2 and Table 3).

```quote
We present the Natural Questions corpus, a question answering data set. Questions consist of real anonymized, aggregated queries issued to the Google search engine. An annotator is presented with a question along with a Wikipedia page from the top 5 search results, and annotates a long answer (typically a paragraph) and a short answer (one or more entities) if present on the page, or marks null if no long/short answer is present. The public release consists of 307,373 training examples with single annotations; 7,830 examples with 5-way annotations for development data; and a further 7,842 examples with 5-way annotated sequestered as test data.
```

## Remarks

- The 323,045 items are the sum of the three splits: 307,373 training examples, 7,830 development examples and 7,842 test examples; the test items are sequestered (Abstract).
- Of the examples, 49% have a long answer and 36% a short answer or a yes/no answer; long answers are mostly paragraphs (73%), then tables (19%), lists (3%), list items (3%) and table rows (1%) (Section 3.3).
- The paper's learned baselines are Document-QA and a pipeline that uses DecAtt for long answers and DocReader for short answers; it also reports three untrained baselines (first paragraph, most frequent, closest question). DecAtt+DocReader reaches 54.8% F1 on development long answers and 31.4% on development short answers, against the super-annotator's 90.0% precision and 84.6% recall on long answers and 79.1% and 72.6% on short answers on the development set (Section 6 and Table 3).
- The evaluation measure is not exact match: the paper argues that five-way annotations account for genuine ambiguity in whether an answer is acceptable and in which answer is best, and it defines the measure so that a prediction can match any one of the five annotations (Sections 4.4 and 5.1).
