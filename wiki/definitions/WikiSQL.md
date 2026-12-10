---
type: definition
kind: object
axis: [data, target]
summary: A dataset of natural-language questions over tables with their SQL queries, used to evaluate fine-tuning of language models.
source: "[[hu2021lora]]"
locator: "Appendix C"
review: draft
---

**WikiSQL** is a dataset of $56{,}355$ training and $8{,}421$ validation examples, introduced by Zhong et al. (2017). Each example pairs a natural-language question and a table schema with the SQL query that answers it. The paper encodes the context as the table schema and the query, and the target as the SQL query, and evaluates the logical form validation accuracy of the generated query.

```quote
WikiSQL is introduced in Zhong et al. (2017) and contains $56,355$/$8,421$ training/validation examples. The task is to generate SQL queries from natural language questions and table schemata. We encode context as $x=\{\text{table schema},\text{query}\}$ and target as $y=\{\text{SQL}\}$.
```

## Remarks

- The numbers are the training and validation sizes the paper reports; the test split is not mentioned in this passage.
- The paper cites Zhong et al. (2017) for the dataset; this note describes only what the paper says about it.
