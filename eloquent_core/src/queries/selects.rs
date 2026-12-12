use crate::{interpolate_raw, Columnable, Function, QueryBuilder, Select, Selectable, ToSql};

impl QueryBuilder {
    fn add_select<T: Selectable>(
        mut self,
        column: T,
        function: Option<Function>,
        alias: Option<String>,
    ) -> Self {
        match column.to_select_column() {
            Ok(column) => self.selects.push(Select {
                function,
                column,
                alias,
            }),
            Err(error) => {
                self.error.get_or_insert(error);
            }
        }

        self
    }

    /// Select single or multiple columns from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select("origin");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT origin FROM flights"
    /// );
    /// ```
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select(vec!["origin", "destination"]);
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT origin, destination FROM flights"
    /// );
    /// ```
    ///
    /// ```
    /// use eloquent_core::{QueryBuilder, SubqueryBuilder};
    ///
    /// let subquery = SubqueryBuilder::new()
    ///     .table("flights")
    ///     .select_avg("duration_in_min", "avg_duration_in_min");
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_as(subquery, "avg_duration");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT (SELECT AVG(duration_in_min) AS avg_duration_in_min FROM flights) AS avg_duration FROM flights"
    /// );
    /// ```
    pub fn select<T>(mut self, columns: T) -> Self
    where
        T: Columnable,
    {
        let columns = columns.to_columns();

        for column in columns.iter() {
            self.selects.push(Select {
                function: None,
                column: column.to_string(),
                alias: None,
            });
        }

        self
    }

    /// Select a single column from the table with an alias.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_as("origin", "from")
    ///     .select_as("destination", "to");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT origin AS from, destination AS to FROM flights"
    /// );
    /// ```
    pub fn select_as<T>(self, column: T, alias: &str) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, None, Some(alias.to_string()))
    }

    /// Select a raw SQL expression from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_raw("flight_duration * ? as delay_in_min", vec![5]);
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT flight_duration * 5 as delay_in_min FROM flights"
    /// );
    /// ```
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_raw(
    ///         "flight_duration * ? as delay_in_min, delay_in_min * ? as delay_in_hr",
    ///         vec![5, 60],
    ///     );
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT flight_duration * 5 as delay_in_min, delay_in_min * 60 as delay_in_hr FROM flights"
    /// );
    /// ```
    pub fn select_raw(mut self, raw: &str, values: Vec<impl ToSql + 'static>) -> Self {
        match interpolate_raw(raw, values) {
            Ok(column) => self.selects.push(Select {
                function: None,
                column,
                alias: None,
            }),
            Err(error) => {
                self.error.get_or_insert(error);
            }
        }

        self
    }

    /// Select the count of all rows from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_count("id", "id_count");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT COUNT(id) AS id_count FROM flights"
    /// );
    /// ```
    pub fn select_count<T>(self, column: T, alias: &str) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, Some(Function::Count), Some(alias.to_string()))
    }

    /// Select the minimum value of a column from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_min("flight_duration", "flight_duration_min");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT MIN(flight_duration) AS flight_duration_min FROM flights"
    /// );
    /// ```
    pub fn select_min<T>(self, column: T, alias: &str) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, Some(Function::Min), Some(alias.to_string()))
    }

    /// Select the maximum value of a column from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_max("flight_duration", "flight_duration_max");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT MAX(flight_duration) AS flight_duration_max FROM flights"
    /// );
    /// ```
    pub fn select_max<T>(self, column: T, alias: &str) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, Some(Function::Max), Some(alias.to_string()))
    }

    /// Select the average value of a column from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_avg("flight_duration", "flight_duration_avg");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT AVG(flight_duration) AS flight_duration_avg FROM flights"
    /// );
    /// ```
    pub fn select_avg<T>(self, column: T, alias: &str) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, Some(Function::Avg), Some(alias.to_string()))
    }

    /// Select the sum of all values in a column from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_sum("flight_duration", "flight_duration_sum");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT SUM(flight_duration) AS flight_duration_sum FROM flights"
    /// );
    /// ```
    pub fn select_sum<T>(self, column: T, alias: &str) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, Some(Function::Sum), Some(alias.to_string()))
    }

    /// Select the distinct values of a column from the table.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select_distinct("origin");
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT DISTINCT origin FROM flights"
    /// );
    /// ```
    pub fn select_distinct<T>(self, column: T) -> Self
    where
        T: Selectable,
    {
        self.add_select(column, None, None).distinct()
    }

    /// Select only distinct rows.
    ///
    /// ```
    /// use eloquent_core::QueryBuilder;
    ///
    /// let result = QueryBuilder::new()
    ///     .table("flights")
    ///     .select(vec!["origin", "destination"])
    ///     .distinct();
    ///
    /// assert_eq!(
    ///     result.sql().unwrap(),
    ///     "SELECT DISTINCT origin, destination FROM flights"
    /// );
    /// ```
    pub fn distinct(mut self) -> Self {
        self.distinct = true;

        self
    }
}

#[cfg(test)]
mod tests {
    use crate::{error::EloquentError, QueryBuilder, SubqueryBuilder};

    #[test]
    fn test_select_with_select_distinct() {
        let result = QueryBuilder::new()
            .table("flights")
            .select("origin")
            .select_distinct("destination")
            .sql();

        assert_eq!(
            result.unwrap(),
            "SELECT DISTINCT origin, destination FROM flights"
        );
    }

    #[test]
    fn test_select_raw_value_containing_question_mark() {
        let result = QueryBuilder::new()
            .table("flights")
            .select_raw("CONCAT(?, ?) AS label", vec!["why?", "now"])
            .sql();

        assert_eq!(
            result.unwrap(),
            "SELECT CONCAT('why?', 'now') AS label FROM flights"
        );
    }

    #[test]
    fn test_select_raw_missing_value() {
        let result = QueryBuilder::new()
            .table("flights")
            .select_raw("duration * ? + ?", vec![5])
            .sql();

        assert_eq!(result, Err(EloquentError::MissingPlaceholders));
    }

    #[test]
    fn test_invalid_subquery_column_returns_error() {
        let subquery = SubqueryBuilder::new()
            .table("users")
            .select("id")
            .r#where("name", "x\\");

        let result = QueryBuilder::new()
            .table("flights")
            .select_as(subquery, "user_id")
            .sql();

        assert_eq!(result, Err(EloquentError::UnsafeBackslash));
    }

    #[test]
    fn test_subquery_column_without_table_returns_error() {
        let result = QueryBuilder::new()
            .table("flights")
            .select_as(SubqueryBuilder::new().select("id"), "user_id")
            .sql();

        assert_eq!(result, Err(EloquentError::MissingTable));
    }
}
