---
type: result
summary: In a meta-analysis of BIG-Bench, claimed emergent abilities appear under at most 5 of the 39 preferred metrics, and LaMDA's emergent abilities disappear under the continuous Brier Score.
rigor: empirical
provenance: published
source: "[[schaeffer2023emergent]]"
locator: "Section 4 and Figures 5 and 6"
about: ["[[Emergent capabilities]]"]
uses: ["[[Emergent ability]]"]
unreported: [data, architecture, target, initialization, objective, algorithm]
review: draft
---

[[schaeffer2023emergent]] analyse on which metrics the emergent abilities claimed on BIG-Bench appear. Of the 39 preferred BIG-Bench metrics, at most 5 show emergence, and several of those are nonlinear or discontinuous; the two metrics Multiple Choice Grade and Exact String Match account for more than 92% of the claimed emergent abilities. Because the emergence score only suggests emergence, the authors also analyse the task–metric–model-family triplets hand-annotated by BIG-Bench, which show emergent abilities under 4 of the 39 metrics. The population-level prediction is thus supported: emergent abilities appear predominantly on specific metrics, not on task–model-family pairs. On the LaMDA family, whose outputs are available through BIG-Bench, the emergent abilities measured under the discontinuous Multiple Choice Grade disappear when the metric is changed to the continuous Brier Score on the same tasks.

```quote
We found that most metrics used in BIG-Bench have zero task-model family pairs that exhibit emergent abilities: of the 39 preferred metrics in BIG-Bench, at most 5 display emergence (Fig. 5A). [...] 2 metrics account for $>92\%$ of claimed emergent abilities (Fig. 5C): Multiple Choice Grade and Exact String Match. [...] LaMDA’s emergent abilities on the discontinuous Multiple Choice Grade disappeared when we changed the metric to the continuous Brier Score (Fig. 6).
```

## Method

Empirical. [[schaeffer2023emergent]] score task–metric–model-family triplets of the published BIG-Bench results with an emergence score taken from previous work, and separately analyse the triplets hand-annotated by BIG-Bench; for LaMDA they identify the tasks on which LaMDA is emergent under Multiple Choice Grade and re-score those same tasks under the Brier Score (Section 4).

## Remarks

- The paper states that emergence claims may be infected by a failure to control for multiple comparisons: BIG-Bench alone has at least 220 tasks, about 40 metrics per task and about 10 model families, so about $10^6$ triplets, and some of them will show a sharp curve by chance (Section 7 of [[schaeffer2023emergent]]).
- The Brier Score change is the sharpest single test: the same model outputs, scored by a different metric, stop showing the ability.