---
type: assumption
summary: "Five incremental stream groups built from seven sentence-level text classification and relation extraction datasets, with 5 to 15 tasks per stream."
axis: [data, target]
source: "[[kim2026revisiting]]"
locator: "Section 4.1"
review: draft
---

The benchmark consists of five incremental stream groups built from seven sentence-level datasets: the three Topic3Datasets (AGNews, DBPedia and Yahoo Answers), CLINC150, Banking77, FewRel and TACRED, with each stream holding 5 to 15 tasks.

```quote
We evaluate five benchmark groups spanning seven sentence-level datasets, as shown in Table 6. Each benchmark group defines its own incremental stream, with task counts ranging from 5 to 15.
For text classification, we use three datasets, AGNews, DBPedia, and Yahoo Answers, as Topic3Datasets (Zhang et al., 2015). For intent classification, we use CLINC150 (Larson et al., 2019) and Banking77 (Casanueva et al., 2020). Finally, for relation extraction, we use FewRel (Han et al., 2018) and TACRED (Zhang et al., 2017).
```

## Remarks

The dataset definitions and class counts are described in Table 6 of the source; the streams are treated as benchmark groups spanning text classification, intent classification and relation extraction.
