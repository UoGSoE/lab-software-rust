import { Badge, Button, Callout, Dropdown, Heading, Input, Separator, Table, Text } from '@fluxui-dev/react';
import {
    ArrowUturnLeftIcon,
    EllipsisHorizontalIcon,
    MagnifyingGlassIcon,
    PencilSquareIcon,
    PlusIcon,
    TrashIcon,
} from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useState } from 'react';

import SoftwareModal, { openSoftwareModal, type Software } from '@/components/SoftwareModal';
import AppLayout from '@/layouts/AppLayout';

interface Props {
    academicSession: string;
    isPastYear: boolean;
    canEdit: boolean;
    software: Software[];
}

export default function Index({ academicSession, isPastYear, canEdit, software }: Props) {
    const [search, setSearch] = useState('');
    const term = search.trim().toLowerCase();
    const shown = software.filter((software) => software.name.toLowerCase().includes(term));

    return (
        <AppLayout>
            <Head title="College-wide software" />

            <div className="flex flex-col justify-between gap-4 md:flex-row md:items-center">
                <div>
                    <Heading size="xl" level={1}>
                        College-wide software
                    </Heading>
                    <Text>Session {academicSession}</Text>
                </div>

                {canEdit && (
                    <Button icon={PlusIcon} variant="filled" onClick={() => openSoftwareModal({ collegeWide: true })}>
                        Add software
                    </Button>
                )}
            </div>

            <Text className="mt-4">
                This software is installed on every student PC on campus, so there's no need to request it for your
                course.
            </Text>

            {isPastYear && (
                <Callout
                    className="mt-6"
                    variant="warning"
                    heading={`You're looking at ${academicSession}`}
                    text="Past academic years can't be changed."
                />
            )}

            <Separator className="mt-6" />

            <Input
                className="mt-6 md:w-80"
                icon={MagnifyingGlassIcon}
                placeholder="Search"
                aria-label="Search college-wide software"
                value={search}
                onValueChange={setSearch}
                clearable
            />

            {shown.length === 0 ? (
                <Text className="mt-6">
                    {software.length === 0
                        ? 'No college-wide software has been added yet.'
                        : 'Nothing matches that search.'}
                </Text>
            ) : (
                <Table className="mt-6">
                    <Table.Columns>
                        <Table.Column className="w-1/2">Package</Table.Column>
                        <Table.Column>Version</Table.Column>
                        <Table.Column className="hidden md:table-cell">O/S</Table.Column>
                        {canEdit && (
                            <Table.Column className="w-0">
                                <span className="sr-only">Actions</span>
                            </Table.Column>
                        )}
                    </Table.Columns>
                    <Table.Rows>
                        {shown.map((software) => (
                            <Table.Row key={software.id}>
                                <Table.Cell>
                                    {software.removed_at && (
                                        <Badge color="red" rounded className="mr-2">
                                            Marked for removal
                                        </Badge>
                                    )}
                                    {software.name}
                                </Table.Cell>
                                <Table.Cell>{software.version}</Table.Cell>
                                <Table.Cell className="hidden md:table-cell">{software.os.join(', ')}</Table.Cell>
                                {canEdit && (
                                    <Table.Cell>
                                        <Dropdown align="end">
                                            <Dropdown.Trigger>
                                                <Button
                                                    icon={EllipsisHorizontalIcon}
                                                    size="sm"
                                                    variant="ghost"
                                                    inset="top bottom"
                                                    tooltip={`Actions for ${software.name}`}
                                                />
                                            </Dropdown.Trigger>
                                            <Dropdown.Menu>
                                                <Dropdown.Item
                                                    icon={PencilSquareIcon}
                                                    onClick={() => openSoftwareModal({ software, collegeWide: true })}
                                                >
                                                    Change
                                                </Dropdown.Item>
                                                <Dropdown.Separator />
                                                {software.removed_at ? (
                                                    <Dropdown.Item
                                                        icon={ArrowUturnLeftIcon}
                                                        href={`/software/${software.id}/removal`}
                                                        method="delete"
                                                        preserveScroll
                                                    >
                                                        Keep it after all
                                                    </Dropdown.Item>
                                                ) : (
                                                    <Dropdown.Item
                                                        icon={TrashIcon}
                                                        variant="danger"
                                                        href={`/software/${software.id}/removal`}
                                                        method="post"
                                                        preserveScroll
                                                    >
                                                        Remove
                                                    </Dropdown.Item>
                                                )}
                                            </Dropdown.Menu>
                                        </Dropdown>
                                    </Table.Cell>
                                )}
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}

            <SoftwareModal />
        </AppLayout>
    );
}
