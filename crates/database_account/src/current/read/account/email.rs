use database::{DieselDatabaseError, define_current_read_commands};
use diesel::prelude::*;
use model::{AccountIdInternal, EmailLoginTokenRow, UnixTime};
use model_account::{
    AccountEmailSendingStateRaw, EmailAddress, EmailChangeLimits, EmailLoginLimits,
    EmailLoginTokens, EmailVerificationLimits,
};
use simple_backend_utils::Result;

use crate::IntoDatabaseError;

define_current_read_commands!(CurrentReadAccountEmail);

impl CurrentReadAccountEmail<'_> {
    pub fn email_sending_states(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<AccountEmailSendingStateRaw, DieselDatabaseError> {
        use crate::schema::account_email_sending_state::dsl::*;

        account_email_sending_state
            .filter(account_id.eq(id.as_db_id()))
            .select(AccountEmailSendingStateRaw::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(id)
            .map(|data| data.unwrap_or_default())
    }

    pub fn find_account_by_email_verification_token(
        &mut self,
        token: Vec<u8>,
    ) -> Result<Option<(AccountIdInternal, UnixTime)>, DieselDatabaseError> {
        use model::schema::{
            account_email_verification_token, account_email_verification_token_time, account_id,
        };

        let data = account_email_verification_token::table
            .inner_join(account_id::table)
            .inner_join(
                account_email_verification_token_time::table
                    .on(account_email_verification_token_time::account_id
                        .eq(account_email_verification_token::account_id)),
            )
            .filter(account_email_verification_token::token.eq(token))
            .select((
                AccountIdInternal::as_select(),
                account_email_verification_token_time::unix_time,
            ))
            .first(self.conn())
            .optional()
            .into_db_error(())?;

        Ok(data)
    }

    pub fn email_verification_token(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<(Option<Vec<u8>>, Option<UnixTime>), DieselDatabaseError> {
        use model::schema::{
            account_email_verification_token, account_email_verification_token_time,
        };

        let token = account_email_verification_token::table
            .filter(account_email_verification_token::account_id.eq(id.as_db_id()))
            .select(account_email_verification_token::token)
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        let time = account_email_verification_token_time::table
            .filter(account_email_verification_token_time::account_id.eq(id.as_db_id()))
            .select(account_email_verification_token_time::unix_time)
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok((token, time))
    }

    pub fn email_verification_token_time(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<Option<UnixTime>, DieselDatabaseError> {
        use model::schema::account_email_verification_token_time::dsl::*;

        let data = account_email_verification_token_time
            .filter(account_id.eq(id.as_db_id()))
            .select(unix_time)
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok(data)
    }

    pub fn find_account_by_email_change_verification_token(
        &mut self,
        token: Vec<u8>,
    ) -> Result<Option<(AccountIdInternal, UnixTime)>, DieselDatabaseError> {
        use model::schema::{account_email_change, account_id};

        let data = account_email_change::table
            .inner_join(account_id::table)
            .filter(account_email_change::email_change_verification_token.eq(token))
            .select((
                AccountIdInternal::as_select(),
                account_email_change::email_change_unix_time,
            ))
            .first(self.conn())
            .optional()
            .into_db_error(())?;

        Ok(data)
    }

    pub fn email_login_tokens(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<EmailLoginTokens, DieselDatabaseError> {
        use model::schema::account_email_login_token::dsl::*;

        let tokens: Option<(Vec<u8>, Vec<u8>)> = account_email_login_token
            .filter(account_id.eq(id.as_db_id()))
            .select((client_token, email_token))
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok(match tokens {
            Some((c, e)) => model_account::EmailLoginTokens {
                client_token: Some(c),
                email_token: Some(e),
            },
            None => model_account::EmailLoginTokens {
                client_token: None,
                email_token: None,
            },
        })
    }

    pub fn email_login_token_time(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<Option<UnixTime>, DieselDatabaseError> {
        use model::schema::account_email_login_token::dsl::*;

        let time: Option<UnixTime> = account_email_login_token
            .filter(account_id.eq(id.as_db_id()))
            .select(unix_time)
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok(time)
    }

    /// Load all login tokens from DB at once.
    pub fn all_email_login_tokens(
        &mut self,
    ) -> Result<Vec<EmailLoginTokenRow>, DieselDatabaseError> {
        use model::schema::{account_email_login_token, account_id};

        let data: Vec<EmailLoginTokenRow> = account_email_login_token::table
            .inner_join(account_id::table)
            .filter(account_email_login_token::unix_time.is_not_null())
            .select((
                AccountIdInternal::as_select(),
                account_email_login_token::client_token,
                account_email_login_token::email_token,
                account_email_login_token::unix_time.assume_not_null(),
            ))
            .load(self.conn())
            .into_db_error(())?
            .into_iter()
            .map(
                |(account_id, client_token, email_token, unix_time)| EmailLoginTokenRow {
                    account_id,
                    client_token,
                    email_token,
                    unix_time,
                },
            )
            .collect();

        Ok(data)
    }

    pub fn email_login_limits(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<Option<EmailLoginLimits>, DieselDatabaseError> {
        use model::schema::account_email_login_limits::dsl::*;

        let data: Option<EmailLoginLimits> = account_email_login_limits
            .filter(account_id.eq(id.as_db_id()))
            .select(EmailLoginLimits::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok(data)
    }

    pub fn email_change_limits(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<Option<EmailChangeLimits>, DieselDatabaseError> {
        use model::schema::account_email_change_limits::dsl::*;

        let data: Option<EmailChangeLimits> = account_email_change_limits
            .filter(account_id.eq(id.as_db_id()))
            .select(EmailChangeLimits::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok(data)
    }

    pub fn email_verification_limits(
        &mut self,
        id: AccountIdInternal,
    ) -> Result<Option<EmailVerificationLimits>, DieselDatabaseError> {
        use model::schema::account_email_verification_limits::dsl::*;

        let data: Option<EmailVerificationLimits> = account_email_verification_limits
            .filter(account_id.eq(id.as_db_id()))
            .select(EmailVerificationLimits::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(id)?;

        Ok(data)
    }

    pub fn account_id_from_email(
        &mut self,
        email: EmailAddress,
    ) -> Result<Option<AccountIdInternal>, DieselDatabaseError> {
        use crate::schema::{account_email_address_state, account_id};

        let found_account: Option<AccountIdInternal> = account_email_address_state::table
            .inner_join(account_id::table)
            .filter(account_email_address_state::email.eq(email))
            .select(AccountIdInternal::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(())?;

        Ok(found_account)
    }

    /// Find account ID by email address.
    ///
    /// If no account has the email address as its current email address,
    /// the first account with a matching pending email address change is
    /// returned.
    pub fn account_id_from_email_or_pending_email(
        &mut self,
        email: EmailAddress,
    ) -> Result<Option<AccountIdInternal>, DieselDatabaseError> {
        if let Some(found) = self.account_id_from_email(email.clone())? {
            return Ok(Some(found));
        }

        use crate::schema::{account_email_change, account_id};

        let found_pending_account: Option<AccountIdInternal> = account_email_change::table
            .inner_join(account_id::table)
            .filter(account_email_change::email_change.eq(email))
            .order((
                account_email_change::email_change_unix_time,
                account_email_change::account_id,
            ))
            .select(AccountIdInternal::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(())?;

        Ok(found_pending_account)
    }

    pub fn email_registration_limits(
        &mut self,
    ) -> Result<Option<model::EmailRegistrationLimits>, DieselDatabaseError> {
        use crate::schema::email_registration_limits::dsl::*;

        email_registration_limits
            .filter(row_type.eq(0))
            .select(model::EmailRegistrationLimits::as_select())
            .first(self.conn())
            .optional()
            .into_db_error(())
    }

    pub fn email_address_history_entries(
        &mut self,
        account: AccountIdInternal,
    ) -> Result<Vec<model_account::EmailAddressHistoryEntry>, DieselDatabaseError> {
        use crate::schema::account_email_address_history::dsl::*;

        let entries: Vec<model_account::EmailAddressHistoryEntry> = account_email_address_history
            .filter(account_id.eq(account.as_db_id()))
            .order(change_unix_time.asc())
            .select(model_account::EmailAddressHistoryEntry::as_select())
            .load(self.conn())
            .into_db_error(account)?;

        Ok(entries)
    }

    pub fn email_address_history_count(
        &mut self,
        account: AccountIdInternal,
    ) -> Result<i64, DieselDatabaseError> {
        use crate::schema::account_email_address_history::dsl::*;

        let count = account_email_address_history
            .filter(account_id.eq(account.as_db_id()))
            .count()
            .get_result(self.conn())
            .into_db_error(account)?;

        Ok(count)
    }

    pub fn email_address_history_oldest_change_unix_time(
        &mut self,
        account: AccountIdInternal,
    ) -> Result<Option<UnixTime>, DieselDatabaseError> {
        use crate::schema::account_email_address_history::dsl::*;

        account_email_address_history
            .filter(account_id.eq(account.as_db_id()))
            .order(change_unix_time.asc())
            .select(change_unix_time)
            .first(self.conn())
            .optional()
            .into_db_error(account)
    }
}
