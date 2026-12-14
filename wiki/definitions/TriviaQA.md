---
type: definition
kind: object
family: benchmark
summary: "A reading comprehension benchmark of 95K trivia questions with automatically gathered web and Wikipedia evidence documents, scored by exact match and word-level F1 against the gold answers."
source: "[[joshi2017triviaqa]]"
locator: "Section 2, Table 2, Section 6.1"
measures: "Whether a system answers free-form trivia questions written by trivia enthusiasts, from automatically gathered evidence documents that vary widely from the questions in wording and structure and often require reasoning over multiple sentences."
domain: [knowledge, language]
metric: "Exact match (EM) and F1 over words in the answer(s), the same metrics as SQuAD; one gold answer for numerical and free-form answers, and Wikipedia aliases count as valid answers for entity answers. The Wikipedia domain is evaluated per question and the web domain per document."
items: 95956
review: draft
---

**TriviaQA** is a benchmark for reading comprehension: 95,956 question-answer pairs authored by trivia enthusiasts on 14 trivia and quiz-league websites, each paired with evidence documents gathered automatically from Bing web search results and from Wikipedia pages linked to the entities in the question, 662,659 documents in all and six per question on average ([[joshi2017triviaqa]], Section 3, Table 2). A task instance is a question $q$, a set of evidence documents $D$ and a gold answer string $a$, which the task formulation assumes appears as a substring of some document in $D$; because the evidence is gathered without regard to the task, it is distant supervision rather than annotation, the assumption that a document containing the answer answers the question holding over 75% of the time, and the evidence contains the answer for 79.7% of the Wikipedia-domain and 75.4% of the web-domain questions; a human annotator answering from the evidence reached 79.6% and 75.3% ([[joshi2017triviaqa]], Sections 2 and 4). Systems are scored with the SQuAD metrics, exact match and F1 over words in the answer(s), with Wikipedia aliases accepted as valid answers for entity answers, reported per question on the Wikipedia domain and per document on the web domain ([[joshi2017triviaqa]], Section 6.1).

> [!notation]
> - $q$ — a question of the dataset, a text string written in full sentences.
> - $D$ — the set of evidence documents paired with a question.
> - $a$ — the gold answer to a question, a text string that the task formulation assumes appears as a substring of some document of $D$.

```quote
We present TriviaQA, a challenging reading comprehension dataset containing over 650K question-answer-evidence triples. TriviaQA includes 95K question-answer pairs authored by trivia enthusiasts and independently gathered evidence documents, six per question on average, that provide high quality distant supervision for answering the questions.
```

## Remarks

- The questions cover varied topics and are compositional: the average question is 14 words, and in a manual analysis of 100 question-evidence pairs from the Wikipedia domain, which the paper reports the analysis of the web domain to resemble, 69% of questions have a different syntactic structure from their answer sentence, 41% are lexically different, 40% require reasoning over multiple sentences (three times the rate of SQuAD) and 17% require world knowledge (Section 4, Table 5). In a separate sample of 200 question-answer pairs, 92.85% of the answers are Wikipedia titles, 4.17% numerical expressions and the rest open-ended noun and verb phrases (Section 4).
- The paper's baselines — a random entity baseline, an entity classifier over Wikipedia-title n-grams and BiDAF — reach about 40% EM on the Wikipedia domain and 47–51% on the web domain, against human performance of 79.7% (Wikipedia) and 75.4% (web) (Section 6, Table 7). The question-answer pairs are split 80/10/10 into train, development and test; the paper also releases a clean, human-annotated verified subset of 1,975 question-document-answer triples for evaluation (Sections 1 and 6.2, Table 6).
- `items` counts the 95,956 question-answer pairs of the filtered dataset (Table 2); the paper also released the full unfiltered dataset with 110,495 QA pairs and 740K evidence documents (Section 3).
