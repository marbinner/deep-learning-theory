---
type: assumption
summary: Curated inputs are simple, unambiguous factual statements on fixed templates and topics, alongside uncurated datasets whose statements are more diverse and sometimes ambiguous.
axis: data
source: "[[marks2024geometry]]"
locator: "Section 2"
review: draft
---

The curated inputs are simple, unambiguous, declarative factual statements, drawn from datasets built on fixed templates and topics; the paper also uses uncurated factual-claim datasets from prior work whose statements are more diverse and sometimes ambiguous, malformed, controversial, or difficult to understand. Their truth value is the factuality of the statement itself, not whether the model will answer a question correctly or whether the statement is likely to appear in text.

```quote
Clear scope. We scope “truth” to mean factuality, i.e. the truth or falsehood of a factual statement. [...] Statements are simple, uncontroversial, and unambiguous. In order to separate our interpretability analysis from questions of LLM capabilities, we work only with statements whose factuality our models are very likely to understand. [...] Controllable structural and topical diversity. We structure our data as a union of smaller datasets. In each individual dataset, statements follow a fixed template and topic. However, the inter-dataset variation is large: in addition to covering different topics, we also—following Levinstein & Herrmann (2023)—introduce structural diversity by negating statements with ”not” or taking logical conjunctions/disjunctions
```

## Remarks

- The curated datasets are `cities`, `neg_cities`, `sp_en_trans`, `neg_sp_en_trans`, `larger_than`, `smaller_than`, `cities_cities_conj` and `cities_cities_disj`; the uncurated datasets are `companies_true_false`, `common_claim_true_false` and `counterfact_true_false`; `likely` is a separate nonfactual dataset of probable versus improbable completions (Table 1).
- The paper excludes questions and answers, deceptive expressions of opinion, and compliance with an instruction to answer incorrectly, which it does not count as truth-valued statements (Appendix A).
