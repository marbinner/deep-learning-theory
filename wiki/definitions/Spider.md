---
type: definition
kind: object
family: benchmark
summary: "A text-to-SQL benchmark of 10,181 questions and 5,693 complex SQL queries over 200 multi-table databases in 138 domains, where train and test have different queries, databases and domains."
source: "[[yu2018spider]]"
locator: "Abstract; Sections 1, 4-6 and 8"
measures: "The exact set match of a predicted SQL query against the gold query, with no database or query seen in training."
domain: [code, language]
metric: "Exact Matching (all SQL clauses must match, each compared as a set) and Component Matching (F1 of exact set match per clause); Execution Accuracy is defined but not provided in this version."
items: 10181
review: draft
---

**Spider** is a text-to-SQL benchmark of 10,181 natural-language questions with 5,693 unique complex SQL queries, written over 200 databases with multiple tables covering 138 different domains, each question paired with a database schema as input and an executable SQL query as target. Its task definition puts different complex SQL queries and different databases in the train and test sets, so a model must generalize to new queries, new database schemas and new domains, rather than memorize the patterns of one database.

```quote
We present Spider, a large-scale, complex and cross-domain semantic parsing and text-to-SQL dataset annotated by 11 college students. It consists of 10,181 questions and 5,693 unique complex SQL queries on 200 databases with multiple tables, covering 138 different domains. We define a new complex and cross-domain semantic parsing and text-to-SQL task where different complex SQL queries and databases appear in train and test sets. In this way, the task requires the model to generalize well to both new SQL queries and new database schemas.
```

## Remarks

- The evaluation scores the predicted query as a whole by Exact Matching, where every clause must match and each clause is compared as a set, and by Component Matching, the F1 of exact set match per clause; Execution Accuracy is defined in the paper but not provided in this version. For it, a list of gold values for each question is given, and a model selects them and fills them into the right slots in its predicted SQL; the task itself does not evaluate generating values, and Component and Exact Matching exclude value prediction.
- The paper's Abstract and Section 1 say its best model achieves only 12.4% exact matching accuracy on the database split. Table 2 gives, on the database split, 12.4% for SQLNet on the Test set (SQLNet's figures there: 26.2 Test, 12.6 Dev, 12.4 across Easy, Medium, Hard and Extra Hard, 10.9 All), and 4.1% for the best model's overall (All) accuracy, Seq2Seq+Copying.
- The final training split of the paper's experiments adds 752 queries and 1,659 questions from six existing datasets (Restaurants, GeoQuery, Scholar, Academic, IMDB, Yelp); the database split puts 206 databases into 146 train, 20 dev and 40 test.
- `items` counts the questions. The paper reports 200 databases for Spider (Abstract; Section 4); the experiments' database split uses 206 databases, after the six added datasets are included (Section 8).
