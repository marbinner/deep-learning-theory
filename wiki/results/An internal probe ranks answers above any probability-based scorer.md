---
type: result
summary: A linear probe on hidden states of question-answer pairs ranks correct answers above plausible incorrect ones better than every scoring function built from token-level probabilities, in all twelve setups.
rigor: empirical
provenance: published
source: "[[gekhman2025inside]]"
locator: "Section 4.1, Figure 2"
assumes:
  - "[[Closed-book QA with a scored answer pool]]"
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
models: []
about: ["[[Separating ignorance from retrieval failure]]"]
review: draft
---

On Llama-3-8B-Instruct, Mistral-7B-Instruct and Gemma-2-9B-Instruct, answering 1,700 closed-book questions over four Wikidata relations, a linear probe trained on the hidden states of question-answer pairs labeled for correctness measures more knowledge — in the source's sense, ranks more (correct, plausible incorrect) answer pairs correctly — than any of the external scoring functions tested: the token-level probability of the answer given the question, its length-normalized version, and the probability of the token "True" when the model is asked whether the answer is correct. All twelve differences are statistically significant (paired $t$-test, $p<0.05$), with an average relative gap of $40\%$; the gap is $57\%$ for Gemma and $14\%$ for Llama. The source reads this as strong evidence of hidden knowledge, and reads its own result as a lower bound, since it demonstrates the gap with a single internal function.

```quote
Our results strongly indicate the presence of hidden knowledge. Across three LLMs, the internal scoring method consistently measures more knowledge than any external one, with all differences statistically significant and an average relative gap of 40%.
```

## Method

The study is the one the paper describes in Sections 3.1 to 3.2 and 4.1. Plausible answers are approximated by one greedy answer plus 1,000 answers sampled at temperature 1, with the gold answer added by hand when it was not sampled (which happens on 64% of questions on average); correctness is labeled by an LLM judge comparing each answer to the gold answer; questions where every sampled answer is correct are discarded (about 8%). The probe is a logistic regression on the hidden state of the encoded question-answer pair, trained per layer with the best layer chosen on a development set, on question-answer pairs where the greedy answer is correct (positive) against a sampled incorrect answer (negative), with no subject or object overlap between train and test splits. Knowledge is the fraction of ordered (correct, incorrect) pairs ranked correctly, averaged over the question and the pairs.

## Remarks

- The probe is trained on labels of correctness on other questions of the same kind, so its accuracy is a measurement made where the answers are known; the question this page asks is whether such a measurement, made on one question, predicts what rephrasing does to that question's answer.
- The paper's external scorers include P(True), which it finds clearly best among them and which narrows the gap on Llama; the internal scorer beats every one of them.
- The source reports the gap per model and relation but does not break it down by whether the gold answer was sampled, which [[LLMs never generate a fully known fact in a thousand samples yet rank it first]] does.
- The setting is closed-book QA over triplets with a unique answer; the source defines the averaged quantity over a paraphrase set (its `Q(s,r)`) but uses the single original question per fact (`|Q(s,r)|=1`) in its experiments, saying paraphrasing was too expensive; the models are the instruct variants of open-weight models of 7B to 9B parameters (Llama-3-8B-Instruct, Mistral-7B-Instruct, Gemma-2-9B-Instruct) plus a 32B check in the paper's Section 4.5 with fewer sampled answers. The wiki has pages for the base models ([[Llama 3 8B]], [[Mistral 7B]], [[Gemma 2 9B]]), not the instruct variants, so the variants are named here in plain text rather than linked to the base-model pages.