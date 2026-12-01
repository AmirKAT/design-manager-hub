create table building_reg_parts (
    code text primary key,
    title text not null,
    summary text not null,
    sort_order integer not null,
    constraint building_reg_parts_title_not_blank check (length(btrim(title)) > 0),
    constraint building_reg_parts_summary_not_blank check (length(btrim(summary)) > 0)
);

insert into building_reg_parts (code, title, summary, sort_order) values
    ('A', 'Structure', 'Approved Document A covers loading, ground movement, and the structural stability of a building.', 1),
    ('B', 'Fire safety', 'Approved Document B covers means of warning and escape, the spread of fire, and access for the fire service.', 2),
    ('C', 'Site preparation and resistance to contaminants and moisture', 'Approved Document C covers site preparation, contaminants, and resistance to moisture.', 3),
    ('D', 'Toxic substances', 'Approved Document D covers cavity insulation and toxic fumes.', 4),
    ('E', 'Resistance to the passage of sound', 'Approved Document E covers sound insulation between rooms and between dwellings.', 5),
    ('F', 'Ventilation', 'Approved Document F covers the means of ventilation for dwellings and other buildings.', 6),
    ('G', 'Sanitation, hot water safety and water efficiency', 'Approved Document G covers bathrooms, hot water safety, and water efficiency.', 7),
    ('H', 'Drainage and waste disposal', 'Approved Document H covers foul water, rainwater, and solid waste storage.', 8),
    ('J', 'Combustion appliances and fuel storage', 'Approved Document J covers air supply, discharge of products of combustion, and fuel storage.', 9),
    ('K', 'Protection from falling, collision and impact', 'Approved Document K covers stairs, ramps, guards, and protection against impact.', 10),
    ('L', 'Conservation of fuel and power', 'Approved Document L covers the energy performance of new and existing buildings.', 11),
    ('M', 'Access to and use of buildings', 'Approved Document M covers access for people, including people with disabilities.', 12),
    ('O', 'Overheating', 'Approved Document O covers the mitigation of overheating in new residential buildings.', 13),
    ('P', 'Electrical safety', 'Approved Document P covers the design, installation, inspection, and testing of electrical installations in dwellings.', 14),
    ('Q', 'Security', 'Approved Document Q covers unauthorised access to new dwellings.', 15),
    ('R', 'High-speed electronic communications', 'Approved Document R covers the physical infrastructure for high-speed electronic communications networks.', 16),
    ('S', 'Infrastructure for charging electric vehicles', 'Approved Document S covers electric-vehicle charge points in new residential and non-residential buildings.', 17),
    ('T', 'Toilet accommodation', 'Approved Document T covers the design and provision of toilet accommodation in certain buildings.', 18),
    ('7', 'Materials and workmanship', 'Regulation 7 and its approved document cover the materials used and the standards of workmanship.', 19);

create table building_reg_notes (
    workspace_id uuid not null references workspaces (id) on delete cascade,
    part_code text not null references building_reg_parts (code),
    body text not null,
    updated_by uuid not null,
    updated_at timestamptz not null default now(),
    primary key (workspace_id, part_code),
    constraint building_reg_notes_body_not_blank check (length(btrim(body)) > 0)
);

create table construction_updates (
    id uuid primary key,
    workspace_id uuid not null references workspaces (id) on delete cascade,
    title text not null,
    body text not null,
    source_url text,
    published_on date,
    created_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint construction_updates_title_not_blank check (length(btrim(title)) > 0),
    constraint construction_updates_body_not_blank check (length(btrim(body)) > 0)
);

create index construction_updates_workspace_idx
    on construction_updates (workspace_id, published_on desc nulls last, created_at desc);

create trigger construction_updates_set_updated_at
before update on construction_updates
for each row
execute function set_updated_at();
