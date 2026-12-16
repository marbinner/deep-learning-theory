---
type: definition
kind: procedure
summary: A forward-gradient training procedure that attaches a local loss to each module and stops gradients between modules.
axis: algorithm
source: "[[ren2023scaling]]"
locator: "Section 4"
uses: ["[[Forward gradient]]"]
review: draft
---

A **local greedy forward gradient** training procedure partitions a network into modules, attaches a local loss to each module, and inserts a stop-gradient operator between modules so that each perturbation has one corresponding loss and updates only the parameters of its own module. The parameters of each module are then updated with a [[Forward gradient]] of its local loss.

```quote
#### 1) Blockwise loss.

First, we will divide the network into modules in depth. Each module consists of several layers. At the end of each module, we compute a loss function, and that loss is used to update the parameters in that module. This approach is equivalent of adding a “stop gradient” operator in between modules. Such local greedy losses were previously explored in Belilovsky et al. (2019) and Löwe et al. (2019).
```

## Remarks

The source combines blockwise, patchwise and groupwise local losses, and uses the abbreviation LG-FG for local greedy forward gradient.
