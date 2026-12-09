-- Generated from Python SQLAlchemy models -> PostgreSQL DDL


CREATE TABLE account_ledger_entries (
	id SERIAL NOT NULL, 
	user_id INTEGER NOT NULL, 
	order_id INTEGER, 
	kind VARCHAR(24), 
	amount_cents INTEGER NOT NULL, 
	balance_after_cents INTEGER NOT NULL, 
	description VARCHAR(255), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_account_ledger_entries_order_id ON account_ledger_entries (order_id);

CREATE INDEX ix_account_ledger_entries_user_id ON account_ledger_entries (user_id);

CREATE INDEX ix_account_ledger_entries_created_at ON account_ledger_entries (created_at);

CREATE TABLE admin_logs (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	admin_id BIGINT, 
	action VARCHAR(32), 
	target_id BIGINT, 
	detail TEXT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_admin_logs_action ON admin_logs (action);

CREATE INDEX ix_admin_logs_group_id ON admin_logs (group_id);

CREATE INDEX ix_admin_logs_admin_id ON admin_logs (admin_id);

CREATE TABLE admins (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	role VARCHAR(16), 
	permissions TEXT, 
	added_by BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_admin_group_user UNIQUE (group_id, user_id)
);

CREATE INDEX ix_admins_group_id ON admins (group_id);

CREATE INDEX ix_admins_user_id ON admins (user_id);

CREATE TABLE ai_events (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	kind VARCHAR(16), 
	provider VARCHAR(64), 
	prompt TEXT, 
	result TEXT, 
	hit BOOLEAN, 
	latency_ms INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_ai_events_group_id ON ai_events (group_id);

CREATE INDEX ix_ai_events_created_at ON ai_events (created_at);

CREATE TABLE ai_providers (
	id SERIAL NOT NULL, 
	owner_user_id INTEGER, 
	name VARCHAR(64), 
	label VARCHAR(128), 
	base_url VARCHAR(512), 
	api_key VARCHAR(512), 
	model VARCHAR(128), 
	vision_model VARCHAR(128), 
	api_mode VARCHAR(16), 
	vision_api_mode VARCHAR(16), 
	priority INTEGER, 
	enabled BOOLEAN, 
	builtin BOOLEAN, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	UNIQUE (name)
);

CREATE INDEX ix_ai_providers_owner_user_id ON ai_providers (owner_user_id);

CREATE TABLE ai_usage (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	day VARCHAR(10), 
	requests INTEGER, 
	text_requests INTEGER, 
	image_requests INTEGER, 
	samples INTEGER, 
	hits INTEGER, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_ai_usage_group_day UNIQUE (group_id, day)
);

CREATE INDEX ix_ai_usage_day ON ai_usage (day);

CREATE INDEX ix_ai_usage_group_id ON ai_usage (group_id);

CREATE TABLE auction_bids (
	id SERIAL NOT NULL, 
	auction_id INTEGER, 
	user_id BIGINT, 
	amount INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_auction_bids_user_id ON auction_bids (user_id);

CREATE INDEX ix_auction_bids_auction_id ON auction_bids (auction_id);

CREATE TABLE auction_reminders (
	id SERIAL NOT NULL, 
	auction_id INTEGER NOT NULL, 
	ends_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	"window" INTEGER NOT NULL, 
	status VARCHAR(16) NOT NULL, 
	claimed_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	sent_at TIMESTAMP WITHOUT TIME ZONE, 
	message_id BIGINT, 
	last_error VARCHAR(500) NOT NULL, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_auction_reminder_deadline_window UNIQUE (auction_id, ends_at, "window")
);

CREATE TABLE auctions (
	id SERIAL NOT NULL, 
	code VARCHAR(12), 
	group_id BIGINT NOT NULL, 
	creator_id BIGINT NOT NULL, 
	item VARCHAR(255) NOT NULL, 
	description VARCHAR(500) NOT NULL, 
	auction_type VARCHAR(8) NOT NULL, 
	entry_fee INTEGER NOT NULL, 
	start_price INTEGER NOT NULL, 
	step INTEGER NOT NULL, 
	extend_minutes INTEGER NOT NULL, 
	hammer_interval INTEGER NOT NULL, 
	current_price INTEGER NOT NULL, 
	current_bidder BIGINT, 
	status VARCHAR(16) NOT NULL, 
	message_id BIGINT, 
	ends_at TIMESTAMP WITHOUT TIME ZONE, 
	created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	PRIMARY KEY (id)
);

CREATE UNIQUE INDEX ix_auctions_code ON auctions (code);

CREATE INDEX ix_auctions_group_id ON auctions (group_id);

CREATE TABLE console_group_access (
	id SERIAL NOT NULL, 
	user_id INTEGER, 
	group_id BIGINT, 
	role VARCHAR(16), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_console_user_group UNIQUE (user_id, group_id)
);

CREATE INDEX ix_console_group_access_user_id ON console_group_access (user_id);

CREATE INDEX ix_console_group_access_group_id ON console_group_access (group_id);

CREATE TABLE console_users (
	id SERIAL NOT NULL, 
	telegram_id BIGINT, 
	username VARCHAR(128), 
	display_name VARCHAR(255), 
	token_hash VARCHAR(64) NOT NULL, 
	token_value VARCHAR(128), 
	token_expires_at TIMESTAMP WITHOUT TIME ZONE, 
	role VARCHAR(24), 
	is_active BOOLEAN, 
	balance_cents INTEGER NOT NULL, 
	ai_text_daily_quota INTEGER, 
	ai_image_daily_quota INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	last_login_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_console_users_token_expires_at ON console_users (token_expires_at);

CREATE INDEX ix_console_users_is_active ON console_users (is_active);

CREATE UNIQUE INDEX ix_console_users_token_hash ON console_users (token_hash);

CREATE UNIQUE INDEX ix_console_users_telegram_id ON console_users (telegram_id);

CREATE TABLE cross_links (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	linked_group_id BIGINT, 
	created_by BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_cross_link UNIQUE (group_id, linked_group_id)
);

CREATE INDEX ix_cross_links_group_id ON cross_links (group_id);

CREATE INDEX ix_cross_links_linked_group_id ON cross_links (linked_group_id);

CREATE TABLE daily_checkins (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	day DATE, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_daily_checkin UNIQUE (group_id, user_id, day)
);

CREATE INDEX ix_daily_checkins_day ON daily_checkins (day);

CREATE INDEX ix_daily_checkins_group_id ON daily_checkins (group_id);

CREATE INDEX ix_daily_checkins_user_id ON daily_checkins (user_id);

CREATE TABLE global_blacklist (
	id SERIAL NOT NULL, 
	user_id BIGINT, 
	owner_user_id INTEGER, 
	reason VARCHAR(512), 
	added_by BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE UNIQUE INDEX ix_global_blacklist_user_id ON global_blacklist (user_id);

CREATE INDEX ix_global_blacklist_owner_user_id ON global_blacklist (owner_user_id);

CREATE TABLE group_daily_stats (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	day VARCHAR(10), 
	messages INTEGER, 
	joins INTEGER, 
	leaves INTEGER, 
	warns INTEGER, 
	bans INTEGER, 
	deletes INTEGER, 
	ai_requests INTEGER, 
	ai_hits INTEGER, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_daily_stat_group_day UNIQUE (group_id, day)
);

CREATE INDEX ix_group_daily_stats_group_id ON group_daily_stats (group_id);

CREATE INDEX ix_group_daily_stats_day ON group_daily_stats (day);

CREATE TABLE groups (
	id BIGINT NOT NULL, 
	title VARCHAR(255), 
	username VARCHAR(255), 
	chat_type VARCHAR(32), 
	is_active BOOLEAN, 
	owner_id BIGINT, 
	member_count INTEGER, 
	message_count INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	updated_at TIMESTAMP WITHOUT TIME ZONE, 
	anti_ad_enabled BOOLEAN, 
	anti_spam_enabled BOOLEAN, 
	block_forwarded BOOLEAN, 
	max_message_length INTEGER, 
	allowed_domains TEXT, 
	ad_keywords TEXT, 
	warn_limit INTEGER, 
	warn_action VARCHAR(16), 
	mute_minutes INTEGER, 
	flood_limit INTEGER, 
	flood_window INTEGER, 
	flood_action VARCHAR(16), 
	ai_ad_enabled BOOLEAN, 
	ai_assistant_enabled BOOLEAN, 
	ai_chat_enabled BOOLEAN, 
	ai_daily_quota INTEGER, 
	sample_daily_quota INTEGER, 
	ai_provider_id INTEGER, 
	verify_enabled BOOLEAN, 
	verify_timeout INTEGER, 
	require_username BOOLEAN, 
	bio_block_keywords TEXT, 
	invite_redemption BOOLEAN, 
	verification_mode VARCHAR(16), 
	verification_webapp_url VARCHAR(512), 
	welcome_enabled BOOLEAN, 
	welcome_text TEXT, 
	rules_text TEXT, 
	log_channel_id BIGINT, 
	delete_command_messages BOOLEAN, 
	auto_delete_messages BOOLEAN, 
	crossban_enabled BOOLEAN, 
	crossban_mode VARCHAR(16), 
	report_enabled BOOLEAN, 
	report_receive BOOLEAN, 
	report_chat_id BIGINT, 
	points_enabled BOOLEAN, 
	points_per_message INTEGER, 
	points_cooldown INTEGER, 
	daily_bonus INTEGER, 
	points_name VARCHAR(32), 
	PRIMARY KEY (id)
);

CREATE INDEX ix_groups_active_id ON groups (is_active, id);

CREATE INDEX ix_groups_is_active ON groups (is_active);

CREATE TABLE invite_codes (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	code VARCHAR(32), 
	link VARCHAR(512), 
	created_by BIGINT, 
	uses INTEGER, 
	max_uses INTEGER, 
	expires_at TIMESTAMP WITHOUT TIME ZONE, 
	active BOOLEAN, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE UNIQUE INDEX ix_invite_codes_code ON invite_codes (code);

CREATE INDEX ix_invite_codes_group_id ON invite_codes (group_id);

CREATE TABLE keyword_hits (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	keyword VARCHAR(255), 
	content TEXT, 
	action VARCHAR(16), 
	source VARCHAR(16), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_keyword_hits_user_id ON keyword_hits (user_id);

CREATE INDEX ix_keyword_hits_group_id ON keyword_hits (group_id);

CREATE TABLE keywords (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	pattern VARCHAR(255), 
	is_regex BOOLEAN, 
	action VARCHAR(16), 
	reply_text TEXT, 
	note VARCHAR(255), 
	enabled BOOLEAN, 
	created_by BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_keywords_group_id ON keywords (group_id);

CREATE TABLE lotteries (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	creator_id BIGINT, 
	title VARCHAR(255), 
	prize VARCHAR(512), 
	entry_fee INTEGER, 
	winners_count INTEGER, 
	participation_type VARCHAR(16), 
	participation_value VARCHAR(255), 
	draw_type VARCHAR(16), 
	draw_participant_count INTEGER, 
	claim_contact VARCHAR(255), 
	status VARCHAR(16), 
	message_id BIGINT, 
	ends_at TIMESTAMP WITHOUT TIME ZONE, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	hidden_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_lotteries_creator_hidden_id ON lotteries (creator_id, hidden_at, id);

CREATE INDEX ix_lotteries_group_id ON lotteries (group_id);

CREATE INDEX ix_lotteries_group_status ON lotteries (group_id, status);

CREATE TABLE lottery_entries (
	id SERIAL NOT NULL, 
	lottery_id INTEGER, 
	user_id BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_lottery_entry UNIQUE (lottery_id, user_id)
);

CREATE INDEX ix_lottery_entries_user_id ON lottery_entries (user_id);

CREATE INDEX ix_lottery_entries_lottery_id ON lottery_entries (lottery_id);

CREATE TABLE lottery_qualifications (
	id SERIAL NOT NULL, 
	lottery_id INTEGER, 
	user_id BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_lottery_qualification UNIQUE (lottery_id, user_id)
);

CREATE INDEX ix_lottery_qualifications_lottery_id ON lottery_qualifications (lottery_id);

CREATE INDEX ix_lottery_qualifications_user_id ON lottery_qualifications (user_id);

CREATE TABLE lottery_winners (
	id SERIAL NOT NULL, 
	lottery_id INTEGER, 
	user_id BIGINT, 
	drawn_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_lottery_winner UNIQUE (lottery_id, user_id)
);

CREATE INDEX ix_lottery_winners_lottery_id ON lottery_winners (lottery_id);

CREATE INDEX ix_lottery_winners_user_id ON lottery_winners (user_id);

CREATE TABLE member_daily_stats (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	day VARCHAR(10), 
	messages INTEGER, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_member_daily_group_user_day UNIQUE (group_id, user_id, day)
);

CREATE INDEX ix_member_daily_stats_day ON member_daily_stats (day);

CREATE INDEX ix_member_daily_stats_group_id ON member_daily_stats (group_id);

CREATE INDEX ix_member_daily_stats_user_id ON member_daily_stats (user_id);

CREATE TABLE members (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	username VARCHAR(255), 
	first_name VARCHAR(255), 
	is_member BOOLEAN, 
	is_verified BOOLEAN, 
	is_banned BOOLEAN, 
	is_muted BOOLEAN, 
	muted_until TIMESTAMP WITHOUT TIME ZONE, 
	mute_on_rejoin BOOLEAN, 
	verification_restricted BOOLEAN, 
	message_count INTEGER, 
	points INTEGER, 
	last_points_at TIMESTAMP WITHOUT TIME ZONE, 
	joined_at TIMESTAMP WITHOUT TIME ZONE, 
	last_seen TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_member_group_user UNIQUE (group_id, user_id)
);

CREATE INDEX ix_members_user_id ON members (user_id);

CREATE INDEX ix_members_group_id ON members (group_id);

CREATE TABLE payment_channels (
	id SERIAL NOT NULL, 
	name VARCHAR(64), 
	icon VARCHAR(255), 
	channel_type VARCHAR(32), 
	pay_type VARCHAR(32), 
	interact_type VARCHAR(16), 
	sort_weight INTEGER, 
	fee_percent INTEGER, 
	fee_fixed_cents INTEGER, 
	enabled BOOLEAN, 
	version VARCHAR(8), 
	gateway VARCHAR(255), 
	merchant_id VARCHAR(64), 
	merchant_key VARCHAR(255), 
	notify_url VARCHAR(255), 
	return_url VARCHAR(255), 
	currency VARCHAR(8), 
	rate_base VARCHAR(16), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	updated_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_payment_channels_enabled ON payment_channels (enabled);

CREATE TABLE payment_orders (
	id SERIAL NOT NULL, 
	order_no VARCHAR(64) NOT NULL, 
	user_id INTEGER NOT NULL, 
	provider VARCHAR(32), 
	purpose VARCHAR(16), 
	amount_cents INTEGER NOT NULL, 
	currency VARCHAR(8), 
	status VARCHAR(16), 
	trade_no VARCHAR(64), 
	pay_url TEXT, 
	pay_type VARCHAR(32), 
	last_error VARCHAR(255), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	updated_at TIMESTAMP WITHOUT TIME ZONE, 
	paid_at TIMESTAMP WITHOUT TIME ZONE, 
	expires_at TIMESTAMP WITHOUT TIME ZONE, 
	fee_cents INTEGER NOT NULL, 
	channel_id INTEGER, 
	charge_cents INTEGER NOT NULL, 
	charge_currency VARCHAR(8), 
	PRIMARY KEY (id)
);

CREATE INDEX ix_payment_orders_expires_at ON payment_orders (expires_at);

CREATE INDEX ix_payment_orders_channel_id ON payment_orders (channel_id);

CREATE INDEX ix_payment_orders_status ON payment_orders (status);

CREATE INDEX ix_payment_orders_user_id ON payment_orders (user_id);

CREATE UNIQUE INDEX ix_payment_orders_order_no ON payment_orders (order_no);

CREATE TABLE pending_actions (
	id SERIAL NOT NULL, 
	action_type VARCHAR(32) NOT NULL, 
	group_id BIGINT NOT NULL, 
	user_id BIGINT, 
	target_id INTEGER, 
	payload TEXT, 
	attempts INTEGER NOT NULL, 
	last_attempt_at TIMESTAMP WITHOUT TIME ZONE, 
	last_error VARCHAR(500), 
	created_at TIMESTAMP WITHOUT TIME ZONE NOT NULL, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_pending_actions_type_attempts ON pending_actions (action_type, attempts);

CREATE INDEX ix_pending_actions_action_type ON pending_actions (action_type);

CREATE INDEX ix_pending_actions_group_id ON pending_actions (group_id);

CREATE INDEX ix_pending_actions_created_at ON pending_actions (created_at);

CREATE TABLE points_transactions (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	amount INTEGER, 
	balance_after INTEGER, 
	reason VARCHAR(255), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_points_transactions_user_id ON points_transactions (user_id);

CREATE INDEX ix_points_transactions_group_id ON points_transactions (group_id);

CREATE TABLE red_packet_claims (
	id SERIAL NOT NULL, 
	red_packet_id INTEGER, 
	user_id BIGINT, 
	amount INTEGER, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_redpacket_claim UNIQUE (red_packet_id, user_id)
);

CREATE INDEX ix_red_packet_claims_red_packet_id ON red_packet_claims (red_packet_id);

CREATE INDEX ix_red_packet_claims_user_id ON red_packet_claims (user_id);

CREATE TABLE red_packets (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	sender_id BIGINT, 
	total INTEGER, 
	count INTEGER, 
	remaining_amount INTEGER, 
	remaining_count INTEGER, 
	note VARCHAR(255), 
	status VARCHAR(16), 
	message_id BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	expires_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_red_packets_group_id ON red_packets (group_id);

CREATE TABLE report_links (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	subscriber_id BIGINT, 
	created_by BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_report_link UNIQUE (group_id, subscriber_id)
);

CREATE INDEX ix_report_links_subscriber_id ON report_links (subscriber_id);

CREATE INDEX ix_report_links_group_id ON report_links (group_id);

CREATE TABLE reports (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	reporter_id BIGINT, 
	target_user_id BIGINT, 
	reason VARCHAR(512), 
	excerpt TEXT, 
	review_status VARCHAR(16), 
	reviewed_by BIGINT, 
	reviewed_at TIMESTAMP WITHOUT TIME ZONE, 
	review_note VARCHAR(512), 
	message_id BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_reports_group_id ON reports (group_id);

CREATE TABLE required_channels (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	channel_id BIGINT, 
	title VARCHAR(255), 
	username VARCHAR(255), 
	invite_link VARCHAR(512), 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_channel_group_channel UNIQUE (group_id, channel_id)
);

CREATE INDEX ix_required_channels_group_id ON required_channels (group_id);

CREATE TABLE shop_items (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	name VARCHAR(128), 
	description TEXT, 
	cost INTEGER, 
	stock INTEGER, 
	reward_type VARCHAR(16), 
	reward_text TEXT, 
	enabled BOOLEAN, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_shop_items_group_id ON shop_items (group_id);

CREATE TABLE shop_orders (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	item_id INTEGER, 
	cost INTEGER, 
	status VARCHAR(16), 
	detail TEXT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_shop_orders_item_id ON shop_orders (item_id);

CREATE INDEX ix_shop_orders_group_id ON shop_orders (group_id);

CREATE INDEX ix_shop_orders_user_id ON shop_orders (user_id);

CREATE TABLE subscription_plans (
	id SERIAL NOT NULL, 
	name VARCHAR(64), 
	label VARCHAR(128), 
	features TEXT, 
	group_limit INTEGER, 
	ai_daily_quota INTEGER, 
	sample_daily_quota INTEGER, 
	enabled BOOLEAN, 
	PRIMARY KEY (id), 
	UNIQUE (name)
);

CREATE TABLE subscriptions (
	id SERIAL NOT NULL, 
	user_id INTEGER, 
	plan_id INTEGER, 
	status VARCHAR(16), 
	starts_at TIMESTAMP WITHOUT TIME ZONE, 
	expires_at TIMESTAMP WITHOUT TIME ZONE, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_subscriptions_status ON subscriptions (status);

CREATE INDEX ix_subscriptions_user_id ON subscriptions (user_id);

CREATE INDEX ix_subscriptions_plan_id ON subscriptions (plan_id);

CREATE TABLE user_notification_preferences (
	id SERIAL NOT NULL, 
	telegram_id BIGINT NOT NULL, 
	lottery_enabled BOOLEAN, 
	auction_enabled BOOLEAN, 
	updated_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE UNIQUE INDEX ix_user_notification_preferences_telegram_id ON user_notification_preferences (telegram_id);

CREATE TABLE verifications (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	token VARCHAR(64), 
	status VARCHAR(16), 
	message_id BIGINT, 
	message_chat_id BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	passed_at TIMESTAMP WITHOUT TIME ZONE, 
	failed_attempts INTEGER, 
	webapp_expected_hash VARCHAR(128), 
	webapp_data TEXT, 
	webapp_gap_x INTEGER, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_verifications_group_id ON verifications (group_id);

CREATE INDEX ix_verification_group_user_status ON verifications (group_id, user_id, status);

CREATE INDEX ix_verifications_user_id ON verifications (user_id);

CREATE UNIQUE INDEX ix_verifications_token ON verifications (token);

CREATE TABLE warnings (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	admin_id BIGINT, 
	code VARCHAR(32), 
	reason VARCHAR(512), 
	content TEXT, 
	source VARCHAR(16), 
	action VARCHAR(16), 
	review_status VARCHAR(16), 
	review_note VARCHAR(512), 
	reviewed_by BIGINT, 
	reviewed_at TIMESTAMP WITHOUT TIME ZONE, 
	active BOOLEAN, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	expires_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id)
);

CREATE INDEX ix_warnings_user_id ON warnings (user_id);

CREATE INDEX ix_warnings_code ON warnings (code);

CREATE INDEX ix_warnings_group_user_active ON warnings (group_id, user_id, active);

CREATE INDEX ix_warnings_group_id ON warnings (group_id);

CREATE TABLE whitelist (
	id SERIAL NOT NULL, 
	group_id BIGINT, 
	user_id BIGINT, 
	note VARCHAR(255), 
	added_by BIGINT, 
	created_at TIMESTAMP WITHOUT TIME ZONE, 
	PRIMARY KEY (id), 
	CONSTRAINT uq_whitelist_group_user UNIQUE (group_id, user_id)
);

CREATE INDEX ix_whitelist_user_id ON whitelist (user_id);

CREATE INDEX ix_whitelist_group_id ON whitelist (group_id);
