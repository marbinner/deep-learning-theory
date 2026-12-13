---
type: definition
kind: procedure
family: schedule
summary: The learning-rate schedule that multiplies the rate by a constant factor each time a monitored quantity, usually the validation loss, fails to improve for a patience number of epochs.
axis: algorithm
source: "[[ReduceLROnPlateau (Keras)]]"
locator: "the class ReduceLROnPlateau"
warmup: no
decay: step
about: ["[[Learning rate schedules and warmup]]"]
review: draft
---

**Reduce on plateau** is the learning-rate schedule that holds the rate $\eta$ constant until a monitored quantity $v$ — by default the validation loss — stops improving, and then multiplies the rate by a constant factor. Let $\delta$ be the change of the monitored quantity that separates an improvement from a plateau, $N$ the patience, the number of epochs without improvement after which the rate is reduced, and $c$ the factor by which the rate is multiplied at each reduction; the Keras implementation of the callback takes $N = 10$ and $c = 0.1$. At the end of an epoch in which the monitored quantity improves by more than $\delta$ over its best value so far, the count of unimproved epochs resets to zero; otherwise it grows by one, and when it reaches $N$ the rate is replaced by

$$\eta \leftarrow c\,\eta,$$

and the count resets, so that the rate falls by the factor $c$ at each plateau. The rule reads the rate only at the plateaus of the monitored quantity: between them the rate is constant, and how often it falls depends on the training, not on a schedule fixed before the run. The source is the API page of the `ReduceLROnPlateau` callback of Keras, which documents the rule this entry defines.

```quote
Reduce learning rate when a metric has stopped improving.

Models often benefit from reducing the learning rate by a factor of 2-10 once learning stagnates. This callback monitors a quantity and if no improvement is seen for a 'patience' number of epochs, the learning rate is reduced.
```

> [!notation]
> - $v$ — the quantity monitored for improvement, the validation loss by default; the source writes it `monitor`.
> - $\delta$ — the change of the monitored quantity that separates an improvement from a plateau; the source writes it `min_delta`, and calls it the threshold for measuring the new optimum, to only focus on significant changes.
> - $N$ — the patience: the number of epochs without improvement after which the learning rate is reduced; the source writes it `patience`.
> - $c$ — the factor by which the learning rate is multiplied at each reduction; the source writes it `factor`.

## Remarks

- The source gives one instance of the rule as its defaults: `monitor="val_loss"`, `factor=0.1`, `patience=10`, `min_delta=0.0001`, `cooldown=0`, `min_lr=0.0`; the formula above states the rule for any factor below 1, any patience, and any monitored quantity whose direction of improvement the `mode` allows.
- The source also gives a lower bound `min_lr` on the rate, which the formula above leaves out: the implementation does not reduce the rate below it, and applies no further reduction once it is reached.
- The direction of the improvement is set by `mode`: in `'min'` mode the rate is reduced when the monitored quantity has stopped decreasing, in `'max'` mode when it has stopped increasing, and in `'auto'` mode the direction is inferred from the name of the monitored quantity. The formula above states the `'min'` case; the implementation the page links infers that direction for the default monitored `val_loss`, because its name with the `val_` prefix removed is "loss".
- The source adds a `cooldown`: a number of epochs to wait before resuming normal operation after the rate has been reduced, during which the count of unimproved epochs is not increased and no reduction happens.
- The rate is a step function, constant between plateaus and discontinuous at each, as in [[Step decay]]; the difference is when the steps fall. [[Step decay]] divides the rate at a fixed set of steps chosen before the run, while this rule divides it at the plateaus of the monitored quantity, which depend on the training.
- The rule does not raise the rate at the start of training: nothing in the source adds a warmup, so the entry records `warmup: no`, and the decay it records is the step decay, `decay: step`, at the plateaus of the monitored quantity.
- The source is an API reference for one implementation of the rule: it states no experiment, no comparison with other schedules, and no result about when the rule helps.
