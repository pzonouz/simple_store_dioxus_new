tailwind:
	npx @tailwindcss/cli -i ./tailwind.css -o ./assets/tailwind.css --watch
start-postgres:
	docker run --name=postgres --rm -d \
	-e PGDATA=/var/lib/postgresql \
	-e POSTGRES_USER=$(POSTGRES_USER) \
	-e POSTGRES_PASSWORD=$(POSTGRES_PASSWORD) \
	-e POSTGRES_DB=$(POSTGRES_DB) \
	--network=simple_store \
	-p 5432:5432 \
	--volume postgres:/var/lib/postgresql postgres:latest
start-pgadmin:
	docker run --name=pgadmin --rm -d \
	-e PGADMIN_DEFAULT_EMAIL=admin@admin.com \
	-e PGADMIN_LISTEN_PORT=5050 \
	-e PGADMIN_DEFAULT_PASSWORD=secret \
	-e PGADMIN_CONFIG_SERVER_MODE=False \
	-e PGADMIN_CONFIG_MASTER_PASSWORD_REQUIRED=False \
	-p 5050:5050 -v pgadmin \
	-v pgadmin-data:/var/lib/pgadmin \
	--network=simple_store \
	dpage/pgadmin4:latest
migrate-up:
	sqlx migrate run --source ./src/database/migrations

migrate-down:
	sqlx migrate revert --source ./src/database/migrations