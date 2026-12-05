# Contract: DriverHooks and the coordinated call (built)

`Driver::coord_hooks() -> Option<DriverHooks>`; `DriverHooks {id, step_turn, eval_overrides, report_progress}`. `build_handeye_server` collects the hooks of all drivers into one `CoordMiddleware`.

For a call whose `run_cxt.driver_id` equals a driver's `id`:

1. `report_progress(Some(0), "step received")`
2. `step_turn(run_cxt).await`
3. `report_progress(Some(0), "step turn")`
4. `args = eval_overrides(args, run_cxt).await?` (default: args as they are; an error rejects the call and leaves the args untouched)
5. `report_progress(Some(0), "step ready")`

A call without `run_cxt`, with a null one, without `driver_id`, or naming an unknown driver goes through untouched. `run_cxt` stays in the args.
