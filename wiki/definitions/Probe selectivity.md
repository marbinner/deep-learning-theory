---
type: definition
kind: quantity
summary: The accuracy of a probing classifier on its probing task minus its accuracy on a control task whose outputs are random by word type.
source: "[[belinkov2022probing]]"
locator: "Section 4.1"
review: draft
---

For a [[Probing classifier|probing classifier]] $\psi$ scored on a probing sample and on a [[Control task|control task]] for the same property, the **selectivity** is the accuracy on the probing task minus the accuracy on the control task:

$$\mathrm{Sel}(\psi) = \mathrm{Acc}(\psi) - \mathrm{Acc}_{\mathrm{ctl}}(\psi),$$

where $\mathrm{Acc}(\psi)$ is the fraction of the probing sample that the probe labels correctly and $\mathrm{Acc}_{\mathrm{ctl}}(\psi)$ the fraction of the control task that it labels correctly. A probe whose selectivity is near zero scores about as well on outputs that were assigned at random by word type as on the property, so its accuracy on the property does not separate the two.

```quote
They design control tasks, which a probe may only solve by memorizing. In particular, they randomize the labels in $\mathcal{D}_{P}$, creating a new dataset $\mathcal{D}_{P,Rand}$. Then, they define selectivity as the difference between the probing performance on the probing task and the control task: $\textsc{Sel}(g,f,\mathcal{D}_{O},\mathcal{D}_{P},\mathcal{D}_{P,Rand})$ = $\textsc{Perf}(g,f,\mathcal{D}_{O},\mathcal{D}_{P})-\textsc{Perf}(g,f,\mathcal{D}_{O},\mathcal{D}_{P,Rand})$.
```

> [!notation]
> - $\mathrm{Sel}(\psi)$ — the selectivity of the probe $\psi$.
> - $\mathrm{Acc}(\psi)$ — the accuracy of the probe $\psi$ on the probing task.
> - $\mathrm{Acc}_{\mathrm{ctl}}(\psi)$ — the accuracy of the probe $\psi$ on the control task.

## Remarks

The source writes the two accuracies as a general performance measure `Perf` of the probe, the model and the two datasets, because a probe can be scored by something other than accuracy. The definition here is the accuracy, which is the measure the experiments report.

The control task and the linguistic task have the same output space and the same input, so the difference is between two accuracies on tasks of the same form and not between an accuracy and a baseline of another kind.

The source attributes the definition to [[hewitt2019designing]].