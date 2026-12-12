use crate::{error::EloquentError, PerformChecks, QueryBuilder};

pub struct OrderByWithoutSelectedOrAggregateFunction;

impl PerformChecks for OrderByWithoutSelectedOrAggregateFunction {
    fn check(builder: &QueryBuilder) -> Result<(), EloquentError> {
        // ordering by a non-selected column is only invalid with SELECT DISTINCT
        if !builder.distinct || builder.selects.is_empty() {
            return Ok(());
        }

        let columns = builder
            .paginate
            .iter()
            .map(|paginate| &paginate.column)
            .chain(builder.order_by.iter().map(|order_by| &order_by.column));

        for column in columns {
            if !builder.selects.iter().any(|select| {
                select.column == "*" && select.function.is_none()
                    || select.format_column_name_without_alias() == *column
                    || select
                        .alias
                        .as_ref()
                        .map(|alias| alias == column)
                        .unwrap_or(false)
            }) {
                return Err(EloquentError::OrderByWithNonSelectedOrAggregateFunction(
                    column.clone(),
                ));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{error::EloquentError, QueryBuilder};

    #[test]
    fn test_order_by_non_selected_column() {
        let result = QueryBuilder::new()
            .table("users")
            .select("name")
            .order_by_desc("created_at")
            .sql();

        assert_eq!(
            result.unwrap(),
            "SELECT name FROM users ORDER BY created_at DESC"
        );
    }

    #[test]
    fn test_order_by_without_selected_or_aggregate_function_on_distinct() {
        let result = QueryBuilder::new()
            .table("flights")
            .select_distinct("destination")
            .order_by_asc("origin")
            .sql();

        match result {
            Err(EloquentError::OrderByWithNonSelectedOrAggregateFunction(column)) => {
                assert_eq!(column, "origin")
            }
            Err(_error) => panic!(),
            Ok(_value) => panic!(),
        }
    }

    #[test]
    fn test_order_by_selected_column_on_distinct() {
        let result = QueryBuilder::new()
            .table("flights")
            .select_distinct("destination")
            .order_by_asc("destination")
            .sql();

        assert_eq!(
            result.unwrap(),
            "SELECT DISTINCT destination FROM flights ORDER BY destination ASC"
        );
    }

    #[test]
    fn test_paginate_on_non_selected_column_on_distinct() {
        let result = QueryBuilder::new()
            .table("flights")
            .select_distinct("destination")
            .paginate("id", Some(100), 10)
            .sql();

        assert_eq!(
            result,
            Err(EloquentError::OrderByWithNonSelectedOrAggregateFunction(
                "id".to_string()
            ))
        );
    }
}
